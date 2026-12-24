//! Network module — network interface diagnostics and quick actions.

#[cfg(target_os = "windows")]
pub fn module_status() -> &'static str {
    "network: windows backend ready (not yet implemented)"
}

#[cfg(not(target_os = "windows"))]
pub fn module_status() -> &'static str {
    "network: non-windows stub"
}
