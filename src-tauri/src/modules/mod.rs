pub mod apps;
pub mod audit;
pub mod cleaner;
pub mod drivr;
pub mod gemini;
pub mod network;
pub mod startup;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub is_admin: bool,
    pub os_mode: String,
    pub version: String,
}

#[cfg(target_os = "windows")]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(target_os = "windows")]
pub fn run_powershell_silent(script: &str) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Échec exécution PowerShell: {e}"))?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if stderr.is_empty() {
            format!("PowerShell terminé avec code {:?}", output.status.code())
        } else {
            stderr
        })
    }
}

#[cfg(target_os = "windows")]
pub fn run_exe_silent(program: &str, args: &[&str]) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    let output = Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Échec lancement {program}: {e}"))?;

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if output.status.success() {
        Ok(stdout)
    } else {
        Err(if stderr.is_empty() { stdout } else { stderr })
    }
}

pub fn get_system_info() -> SystemInfo {
    #[cfg(target_os = "windows")]
    {
        let is_admin = run_powershell_silent(
            "([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)"
        )
        .map(|s| s.eq_ignore_ascii_case("True"))
        .unwrap_or(false);

        SystemInfo {
            is_admin,
            os_mode: "windows-native".into(),
            version: env!("CARGO_PKG_VERSION").into(),
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        SystemInfo {
            is_admin: false,
            os_mode: "linux-simulation".into(),
            version: env!("CARGO_PKG_VERSION").into(),
        }
    }
}

pub fn relaunch_as_admin() -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        let exe = std::env::current_exe().map_err(|e| format!("Exe introuvable: {e}"))?;
        let path = exe.to_string_lossy().replace('\'', "''");
        let cmd = format!("Start-Process -FilePath '{path}' -Verb RunAs");
        run_powershell_silent(&cmd)?;
        audit::record("system", "UAC_ELEVATE", "werk.exe", "Relance en mode Administrateur demandée", "OK");
        Ok("Relance en mode Administrateur lancée.".into())
    }
    #[cfg(not(target_os = "windows"))]
    {
        audit::record("system", "UAC_ELEVATE", "werk", "Élévation UAC simulée (mode Linux)", "OK");
        Ok("Élévation UAC simulée (disponible nativement sous Windows).".into())
    }
}
