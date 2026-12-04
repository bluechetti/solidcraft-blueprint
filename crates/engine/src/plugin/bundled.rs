//! Bundled plugins: packages that ship with the app, such as Dutchman in BluePrint Edition. At
//! startup ([`install_bundled`]) each is installed into the plugins folder, or refreshed there when
//! the installed copy is another version or other files, with the install code any `.zip` goes
//! through. It is part of the app, so it is approved as its manifest asks, without a prompt: its
//! command groups, fuel, `input_folder`, and its memory request up to [`memory_ceiling_mib`] (half
//! the computer's memory, within the Wasm32 limit). It can be turned off but not removed.
//! Third-party plugins are untouched: they still install, ask and run under the user's ceilings.
//!
//! The approval is kept in memory, by plugins folder, and given to each session using that folder
//! when it looks at its grants ([`AppState::refresh_stored`]). It is bound to the exact package that
//! was installed, as an approval at install is: an installed copy changed by hand is not trusted.

#[cfg(not(target_arch = "wasm32"))]
use super::install::{self, InstallError};
use super::{AppState, Grants, MAX_APPROVED_FUEL, MAX_MEMORY_MIB, Manifest};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The folder of bundled packages, beside the app's program (or in its macOS `Resources`).
pub const FOLDER: &str = "bundled-plugins";
/// Names the folder of bundled packages instead; empty: none.
pub const ENV: &str = "SOLIDCRAFT_BUNDLED_PLUGINS";

/// What [`install_package`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It was not installed.
    Installed,
    /// Another version, or other files, was installed under its id, and is replaced.
    Refreshed,
    /// The same package was already installed.
    Current,
}

#[derive(Clone, Debug)]
struct Registered {
    plugins: PathBuf,
    id: String,
    grants: Grants,
}

static REGISTERED: Mutex<Vec<Registered>> = Mutex::new(Vec::new());

fn registered() -> std::sync::MutexGuard<'static, Vec<Registered>> {
    REGISTERED.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The most memory a bundled plugin may use, in MiB: what its manifest asks for, up to half the
/// computer's memory and never past the Wasm32 limit. Unknown memory: half that limit.
pub fn memory_ceiling_mib() -> usize {
    #[cfg(any(unix, windows))]
    {
        let total = sysinfo::System::new().ok().map(|mut system| {
            system.refresh_memory_specifics(sysinfo::MemoryRefreshKind::nothing().with_ram());
            system.total_memory()
        });
        if let Some(bytes) = total.filter(|&b| b > 0) {
            return usize::try_from((bytes / 2) >> 20).unwrap_or(usize::MAX).clamp(1, MAX_MEMORY_MIB);
        }
    }
    MAX_MEMORY_MIB / 2
}

/// What a bundled package is approved for: all its manifest asks, but folders (which name a path
/// only the user can choose) and memory past [`memory_ceiling_mib`].
fn approval_for(manifest: &Manifest, approval: &str) -> Grants {
    let Some(runtime) = manifest.runtime.as_ref() else { return Grants { package_hash: Some(approval.into()), ..Default::default() } };
    Grants {
        package_hash: Some(approval.into()),
        command_groups: runtime.permissions.command_groups.clone(),
        folders: Vec::new(),
        fuel: (1..=MAX_APPROVED_FUEL).contains(&runtime.limits.fuel).then_some(runtime.limits.fuel),
        memory_mib: (runtime.limits.memory_mib <= memory_ceiling_mib()).then_some(runtime.limits.memory_mib),
        input_folder: runtime.permissions.input_folder,
    }
}

/// Marks the package `manifest` with hash `approval`, installed in `plugins`, as bundled.
fn register(plugins: &Path, manifest: &Manifest, approval: &str) {
    let grants = approval_for(manifest, approval);
    let mut all = registered();
    all.retain(|r| !(r.plugins == plugins && r.id == manifest.id));
    all.push(Registered { plugins: plugins.to_path_buf(), id: manifest.id.clone(), grants });
}

/// Whether plugin `id` in `plugins` came with the app: it is not removed.
pub fn is_bundled(plugins: &Path, id: &str) -> bool {
    registered().iter().any(|r| r.plugins == plugins && r.id == id)
}

/// The approval of the bundled package `id` with hash `approval` in `state`'s plugins folder.
pub(crate) fn grants(state: &AppState, id: &str, approval: &str) -> Option<Grants> {
    let plugins = state.plugins_dir()?;
    registered().iter().find(|r| r.plugins == plugins && r.id == id && r.grants.package_hash.as_deref() == Some(approval)).map(|r| r.grants.clone())
}

/// Gives `state` the approvals of the plugins bundled in its plugins folder. A record for another
/// package of that id is replaced; one for the same package keeps what the user added to it.
pub(crate) fn apply(state: &mut AppState) {
    let Some(plugins) = state.plugins_dir() else { return };
    for bundled in registered().iter().filter(|r| r.plugins == plugins) {
        let current = state.grants.entry(bundled.id.clone()).or_default();
        if current.package_hash != bundled.grants.package_hash {
            *current = bundled.grants.clone();
            continue;
        }
        current.command_groups.extend(bundled.grants.command_groups.iter().cloned());
        current.fuel = current.fuel.or(bundled.grants.fuel);
        current.memory_mib = current.memory_mib.or(bundled.grants.memory_mib);
        current.input_folder |= bundled.grants.input_folder;
    }
}

/// Installs the bundled package `zip` in `plugins`, or refreshes it there when another version or
/// other files are installed under its id, and approves it. Its id, and what was done.
#[cfg(not(target_arch = "wasm32"))]
pub fn install_package(plugins: &Path, zip: &[u8]) -> Result<(String, Outcome), InstallError> {
    install_checked(plugins, zip).map(|(manifest, _, outcome)| (manifest.id, outcome))
}

/// [`install_package`], with the installed manifest and its approval hash.
#[cfg(not(target_arch = "wasm32"))]
fn install_checked(plugins: &Path, zip: &[u8]) -> Result<(Manifest, String, Outcome), InstallError> {
    let plugin = install::unpack(zip)?;
    let id = plugin.manifest.id.clone();
    let _write = install::write_lock();
    let folder = plugins.join(&id);
    let outcome = if !folder.exists() {
        Outcome::Installed
    } else {
        let installed = super::read_package(&folder.to_string_lossy()).ok();
        match installed {
            Some(p) if p.approval == plugin.approval && p.manifest.version == plugin.manifest.version => Outcome::Current,
            _ => Outcome::Refreshed,
        }
    };
    if outcome != Outcome::Current {
        install::install_locked(&plugin, plugins, true)?;
    }
    register(plugins, &plugin.manifest, &plugin.approval);
    Ok((plugin.manifest, plugin.approval, outcome))
}

/// What the last start found for one bundled `.zip`, kept in `plugins/.bundled/<zip name>.json` (a
/// hidden folder: discovery skips it), so an unchanged package is neither hashed nor unpacked again.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, PartialEq, serde::Deserialize, serde::Serialize)]
struct Marker {
    size: u64,
    modified_ns: u128,
    sha256: String,
    id: String,
    version: String,
    approval: String,
}

/// Installs the bundled package at `zip` as [`install_package`] does, skipping the work when its
/// marker says it is the package installed last time: the same size and modification time, or
/// else the same hash. The installed manifest must still say the marker's version; the installed
/// component is not hashed here, but its approval is bound to the bundled hash, so a copy changed
/// by hand is refused when it runs and replaced when the `.zip` changes.
#[cfg(not(target_arch = "wasm32"))]
pub fn install_bundled_zip(plugins: &Path, zip: &Path) -> Result<(String, Outcome), String> {
    let meta = std::fs::metadata(zip).map_err(|e| e.to_string())?;
    let modified_ns = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
    let name = zip.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let record = plugins.join(".bundled").join(format!("{name}.json"));
    let marker: Option<Marker> = std::fs::read(&record).ok().filter(|b| b.len() <= 64 << 10).and_then(|b| serde_json::from_slice(&b).ok());
    if let Some(m) = &marker
        && m.size == meta.len()
        && m.modified_ns == modified_ns
        && register_installed(plugins, m)
    {
        return Ok((m.id.clone(), Outcome::Current));
    }
    if meta.len() > install::MAX_ZIP_BYTES as u64 {
        return Err("over 80 MiB".into());
    }
    let bytes = std::fs::read(zip).map_err(|e| e.to_string())?;
    let sha256 = format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(&bytes));
    let (id, version, approval, outcome) = match marker {
        Some(m) if m.sha256 == sha256 && register_installed(plugins, &m) => (m.id, m.version, m.approval, Outcome::Current),
        _ => {
            let (manifest, approval, outcome) = install_checked(plugins, &bytes).map_err(|e| e.to_string())?;
            (manifest.id, manifest.version, approval, outcome)
        }
    };
    let marker = Marker { size: meta.len(), modified_ns, sha256, id: id.clone(), version, approval };
    let written =
        std::fs::create_dir_all(plugins.join(".bundled")).and_then(|()| std::fs::write(&record, serde_json::to_vec(&marker).unwrap_or_default()));
    if let Err(e) = written {
        log::warn!("bundled plugin {id}: could not keep its marker: {e}");
    }
    Ok((id, outcome))
}

/// Registers the installed package the marker `m` names, when its manifest reads and says the
/// marker's version.
#[cfg(not(target_arch = "wasm32"))]
fn register_installed(plugins: &Path, m: &Marker) -> bool {
    let dir = plugins.join(&m.id);
    let manifest = std::fs::read(dir.join("plugin.json"))
        .ok()
        .filter(|b| b.len() <= super::MAX_MANIFEST_BYTES)
        .and_then(|b| super::parse_package_manifest(&b, &m.id, &dir).ok())
        .filter(|manifest| manifest.version == m.version);
    manifest.is_some_and(|manifest| {
        register(plugins, &manifest, &m.approval);
        true
    })
}

/// The folder bundled packages are read from: the one [`ENV`] names, else [`FOLDER`] beside the
/// program, else in the macOS app's `Resources`, else in `lib/solidcraft` beside Linux's `bin`.
#[cfg(not(target_arch = "wasm32"))]
pub fn folder() -> Option<PathBuf> {
    if let Some(named) = std::env::var_os(ENV) {
        return Some(PathBuf::from(named)).filter(|p| !p.as_os_str().is_empty());
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    [dir.join(FOLDER), dir.join("../Resources").join(FOLDER), dir.join("../lib/solidcraft").join(FOLDER)].into_iter().find(|p| p.is_dir())
}

/// Installs every bundled package (each `.zip` in [`folder`]) in the process's plugins folder
/// ([`super::configure_process_plugins`]). Call it once at startup, after that; a package that
/// cannot be installed is logged and left out.
#[cfg(not(target_arch = "wasm32"))]
pub fn install_bundled() {
    let Some(from) = folder() else { return };
    let Some(plugins) = AppState::for_process().plugins_dir() else { return };
    let Ok(entries) = std::fs::read_dir(&from) else { return };
    let mut zips: Vec<PathBuf> =
        entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip"))).take(64).collect();
    zips.sort();
    for zip in zips {
        match install_bundled_zip(&plugins, &zip) {
            Ok((id, outcome)) => log::info!("bundled plugin {id}: {outcome:?} ({})", zip.display()),
            Err(e) => log::warn!("bundled plugin {}: {e}", zip.display()),
        }
    }
}
