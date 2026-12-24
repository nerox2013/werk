//! Apps module — installed application inventory and management.

#[cfg(target_os = "windows")]
pub fn module_status() -> &'static str {
    "apps: windows backend ready (not yet implemented)"
}

#[cfg(not(target_os = "windows"))]
pub fn module_status() -> &'static str {
    "apps: non-windows stub"
}
