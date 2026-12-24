//! Startup module — startup entry inspection and toggling.

#[cfg(target_os = "windows")]
pub fn module_status() -> &'static str {
    "startup: windows backend ready (not yet implemented)"
}

#[cfg(not(target_os = "windows"))]
pub fn module_status() -> &'static str {
    "startup: non-windows stub"
}
