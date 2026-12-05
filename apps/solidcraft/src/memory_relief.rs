//! Hand memory the allocator holds free back to the system, after work that peaked high and ended:
//! an importer plugin's call and its background Cranelift compile (P16). Without it the system
//! allocator keeps those pages for reuse, and the app's footprint stayed about 1.2 GB higher after
//! one small SLDPRT than the same design opened as a .sc.
//!
//! The allocators have no safe API for it, hence the `unsafe_code`: one call each, no arguments of
//! ours but a null zone (every zone) and a zero goal or pad (as much as it can).

/// Release what the allocator holds free. Cheap when there is little: it only walks free lists.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
pub fn release() {
    unsafe extern "C" {
        // libmalloc (<malloc/malloc.h>): a null zone relieves every zone; goal 0 frees what it can.
        fn malloc_zone_pressure_relief(zone: *mut libc::malloc_zone_t, goal: libc::size_t) -> libc::size_t;
    }
    // SAFETY: a documented libmalloc entry point, given a null zone (all zones) and goal 0; it only
    // returns free pages to the system and touches no memory the program uses.
    let freed = unsafe { malloc_zone_pressure_relief(std::ptr::null_mut(), 0) };
    log::debug!("memory relief: {} MB handed back", freed >> 20);
}

/// Release what the allocator holds free. Cheap when there is little: it only walks free lists.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[allow(unsafe_code)]
pub fn release() {
    // SAFETY: glibc's malloc_trim with pad 0; it only returns free pages at the top of each arena
    // and whole free pages inside them to the system.
    let _ = unsafe { libc::malloc_trim(0) };
}

/// Elsewhere the allocator returns large frees itself (Windows' heap) or has no such call.
#[cfg(not(any(target_os = "macos", all(target_os = "linux", target_env = "gnu"))))]
pub fn release() {}
