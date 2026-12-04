//! `cargo xtask bundle-plugins`: the plugins BluePrint Edition ships with, built as packages the
//! app installs and approves at startup (crates/engine/src/plugin/bundled.rs). Today that is
//! Dutchman (crafts/dutchman), the importer of Fusion, Inventor, SolidWorks and FreeCAD files.
//!
//! It does what crafts/dutchman/scripts/package-plugin.sh does, without wasm-tools: builds
//! `dutchman-plugin` for wasm32-unknown-unknown in Dutchman's own workspace (its lockfile and its
//! `.cargo/config.toml` size settings), binds each wasm-bindgen import its `zip` dependency adds to a
//! stub that traps, wraps the module as a component, refuses one that imports anything but the
//! `craft:plugin` interfaces and `craft:host/limits`, and zips it with its manifest (the workspace's
//! version) and icon. The package is written to target/bundled-plugins/ and copied beside the
//! release programs (target/release/bundled-plugins/), where the app looks for it; `--into DIR`
//! also copies it to DIR, such as an app bundle's Resources/bundled-plugins.

use std::path::{Path, PathBuf};

const DUTCHMAN: &str = "crafts/dutchman";
const PACKAGE: &str = "dutchman-plugin.zip";
/// As the Dutchman script's budget: the app compiles the component when a file is first opened.
const MAX_COMPONENT_BYTES: usize = 67_000_000;

pub fn run(root: &Path, args: &[&str]) -> Result<(), String> {
    let mut build = true;
    let mut into = Vec::new();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match *arg {
            "--no-build" => build = false,
            "--into" => into.push(PathBuf::from(rest.next().ok_or("--into needs a folder")?)),
            other => return Err(format!("bundle-plugins: unknown argument {other}; usage: cargo xtask bundle-plugins [--no-build] [--into DIR]")),
        }
    }
    let dutchman = root.join(DUTCHMAN);
    let target = root.join("target").join("bundled").join("dutchman-wasm");
    if build {
        // Dutchman's own workspace: run from its folder so its .cargo/config.toml applies.
        let mut c = crate::cargo();
        c.current_dir(&dutchman).env("CARGO_TARGET_DIR", &target).args([
            "build",
            "--release",
            "--locked",
            "--target",
            "wasm32-unknown-unknown",
            "-p",
            "dutchman-plugin",
        ]);
        crate::run(c, "cargo build --release --target wasm32-unknown-unknown -p dutchman-plugin (crafts/dutchman)")?;
    }
    let core = target.join("wasm32-unknown-unknown/release/dutchman_plugin.wasm");
    let module = std::fs::read(&core).map_err(|e| format!("{}: {e} (run without --no-build)", core.display()))?;
    let component = componentize(&module)?;
    if component.len() > MAX_COMPONENT_BYTES {
        return Err(format!("dutchman.wasm is {} bytes, over the {MAX_COMPONENT_BYTES} byte budget", component.len()));
    }
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&read(&dutchman.join("crates/dutchman-plugin/plugin.json"))?).map_err(|e| format!("Dutchman's plugin.json: {e}"))?;
    manifest["version"] = serde_json::Value::String(workspace_version(&dutchman)?);
    let manifest = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    let icon = read(&dutchman.join("crates/dutchman-plugin/icons/dutchman.svg"))?;
    let zip = zip(&[("plugin.json", &manifest), ("dutchman.wasm", &component), ("icons/dutchman.svg", &icon)])?;
    let mut folders = vec![root.join("target/bundled-plugins"), root.join("target/release/bundled-plugins")];
    folders.extend(into);
    for folder in folders {
        std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        let path = folder.join(PACKAGE);
        std::fs::write(&path, &zip).map_err(|e| format!("{}: {e}", path.display()))?;
        eprintln!("wrote {} ({} bytes; component {} bytes)", path.display(), zip.len(), component.len());
    }
    Ok(())
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// `[workspace.package] version` of Dutchman's Cargo.toml: a development build never reports an
/// old release, as the Dutchman script says.
fn workspace_version(dutchman: &Path) -> Result<String, String> {
    let text = String::from_utf8(read(&dutchman.join("Cargo.toml"))?).map_err(|e| e.to_string())?;
    let toml: toml::Value = toml::from_str(&text).map_err(|e| format!("crafts/dutchman/Cargo.toml: {e}"))?;
    toml.get("workspace")
        .and_then(|w| w.get("package"))
        .and_then(|p| p.get("version"))
        .and_then(toml::Value::as_str)
        .map(String::from)
        .ok_or_else(|| "crafts/dutchman/Cargo.toml has no [workspace.package] version".into())
}

/// The module as a component, each `__wbindgen*` import bound to a stub that traps (Dutchman never
/// calls them), importing only the craft:plugin interfaces and craft:host/limits.
fn componentize(module: &[u8]) -> Result<Vec<u8>, String> {
    let mut encoder = wit_component::ComponentEncoder::default().module(module).map_err(|e| format!("reading the module: {e:#}"))?;
    for (name, stub) in wbindgen_stubs(module)? {
        encoder = encoder.adapter(&name, &stub).map_err(|e| format!("stubbing {name}: {e:#}"))?;
    }
    let component = encoder.validate(true).encode().map_err(|e| format!("wrapping the module as a component: {e:#}"))?;
    for import in component_imports(&component)? {
        if !(import.starts_with("craft:plugin/") || import.starts_with("craft:host/limits@")) {
            return Err(format!("the component imports {import}, not only craft:plugin interfaces and craft:host/limits"));
        }
    }
    Ok(component)
}

/// For each `__wbindgen*` module the core module imports from: a module exporting every function
/// imported from it, each of the same type, whose body traps.
fn wbindgen_stubs(module: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    use wasmparser::{Parser, Payload, TypeRef};
    let mut types = Vec::new();
    let mut imports: std::collections::BTreeMap<String, Vec<(String, u32)>> = Default::default();
    for payload in Parser::new(0).parse_all(module) {
        match payload.map_err(|e| e.to_string())? {
            Payload::TypeSection(reader) => {
                for ty in reader.into_iter_err_on_gc_types() {
                    types.push(ty.map_err(|e| e.to_string())?);
                }
            }
            Payload::ImportSection(reader) => {
                for import in reader.into_imports() {
                    let import = import.map_err(|e| e.to_string())?;
                    if import.module.starts_with("__wbindgen") {
                        let TypeRef::Func(ty) = import.ty else { return Err(format!("{}: only functions can be stubbed", import.module)) };
                        imports.entry(import.module.to_string()).or_default().push((import.name.to_string(), ty));
                    }
                }
            }
            Payload::CodeSectionStart { .. } => break,
            _ => {}
        }
    }
    let val = |t: &wasmparser::ValType| match t {
        wasmparser::ValType::I32 => Ok(wasm_encoder::ValType::I32),
        wasmparser::ValType::I64 => Ok(wasm_encoder::ValType::I64),
        wasmparser::ValType::F32 => Ok(wasm_encoder::ValType::F32),
        wasmparser::ValType::F64 => Ok(wasm_encoder::ValType::F64),
        other => Err(format!("a wasm-bindgen import of type {other:?} cannot be stubbed")),
    };
    let mut stubs = Vec::new();
    for (name, functions) in imports {
        let (mut type_section, mut function_section, mut exports, mut code) = (
            wasm_encoder::TypeSection::new(),
            wasm_encoder::FunctionSection::new(),
            wasm_encoder::ExportSection::new(),
            wasm_encoder::CodeSection::new(),
        );
        for (index, (function, ty)) in functions.iter().enumerate() {
            let ty = types.get(*ty as usize).ok_or("an import names a missing type")?;
            let params = ty.params().iter().map(val).collect::<Result<Vec<_>, _>>()?;
            let results = ty.results().iter().map(val).collect::<Result<Vec<_>, _>>()?;
            type_section.ty().function(params, results);
            let index = u32::try_from(index).map_err(|e| e.to_string())?;
            function_section.function(index);
            exports.export(function, wasm_encoder::ExportKind::Func, index);
            let mut body = wasm_encoder::Function::new([]);
            body.instructions().unreachable().end();
            code.function(&body);
        }
        let mut stub = wasm_encoder::Module::new();
        stub.section(&type_section).section(&function_section).section(&exports).section(&code);
        stubs.push((name, stub.finish()));
    }
    Ok(stubs)
}

/// The interfaces a component imports.
fn component_imports(component: &[u8]) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    for payload in wasmparser::Parser::new(0).parse_all(component) {
        if let wasmparser::Payload::ComponentImportSection(reader) = payload.map_err(|e| e.to_string())? {
            for import in reader {
                // Interfaces; the type imports wit-component nests inside are not the component's own.
                let import = import.map_err(|e| e.to_string())?;
                if matches!(import.ty, wasmparser::ComponentTypeRef::Instance(_)) {
                    names.push(import.name.name.to_string());
                }
            }
        }
    }
    Ok(names)
}

fn zip(files: &[(&str, &[u8])]) -> Result<Vec<u8>, String> {
    use std::io::Write;
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, bytes) in files {
        out.start_file(*name, options).map_err(|e| e.to_string())?;
        out.write_all(bytes).map_err(|e| e.to_string())?;
    }
    out.finish().map(std::io::Cursor::into_inner).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A module importing two wasm-bindgen functions gets one stub module exporting both, of the
    /// same types, that validates.
    #[test]
    fn wasm_bindgen_imports_get_trapping_stubs_of_their_types() {
        let mut module = wasm_encoder::Module::new();
        let mut types = wasm_encoder::TypeSection::new();
        types.ty().function([wasm_encoder::ValType::I32], []);
        types.ty().function([], [wasm_encoder::ValType::I64]);
        let mut imports = wasm_encoder::ImportSection::new();
        imports.import("__wbindgen_placeholder__", "a", wasm_encoder::EntityType::Function(0));
        imports.import("__wbindgen_placeholder__", "b", wasm_encoder::EntityType::Function(1));
        imports.import("env", "c", wasm_encoder::EntityType::Function(0));
        module.section(&types).section(&imports);
        let stubs = wbindgen_stubs(&module.finish()).unwrap();
        assert_eq!(stubs.len(), 1);
        assert_eq!(stubs[0].0, "__wbindgen_placeholder__");
        wasmparser::Validator::new().validate_all(&stubs[0].1).unwrap();
        let mut exported = Vec::new();
        for payload in wasmparser::Parser::new(0).parse_all(&stubs[0].1) {
            if let wasmparser::Payload::ExportSection(reader) = payload.unwrap() {
                exported.extend(reader.into_iter().map(|e| e.unwrap().name.to_string()));
            }
        }
        assert_eq!(exported, ["a", "b"]);
    }
}
