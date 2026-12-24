//! Cleaner module — safe temporary file and cache cleanup.

#[cfg(target_os = "windows")]
pub fn module_status() -> &'static str {
    "cleaner: windows backend ready (not yet implemented)"
}

#[cfg(not(target_os = "windows"))]
pub fn module_status() -> &'static str {
    "cleaner: non-windows stub"
}
