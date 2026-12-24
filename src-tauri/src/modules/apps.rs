//! Apps module — winget package inventory, upgrades, and clean uninstall.

use serde::{Deserialize, Serialize};
#[cfg(not(target_os = "windows"))]
use std::sync::Mutex;

#[cfg(not(target_os = "windows"))]
static SIM_UPGRADED: Mutex<Vec<String>> = Mutex::new(Vec::new());
#[cfg(not(target_os = "windows"))]
static SIM_REMOVED: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum AppStatus {
    Ok,
    Update,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledApp {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub category: String,
    pub version: String,
    pub available_version: Option<String>,
    pub source: String,
    pub size_mb: u32,
    pub status: AppStatus,
    pub install_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppsReport {
    pub mode: String,
    pub total: usize,
    pub updates_count: usize,
    pub apps: Vec<InstalledApp>,
}

pub fn module_status() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "apps: windows winget CLI"
    }
    #[cfg(not(target_os = "windows"))]
    {
        "apps: simulation linux active"
    }
}

#[cfg(target_os = "windows")]
pub fn list_apps() -> Result<AppsReport, String> {
    let raw_list = crate::modules::run_exe_silent(
        "winget",
        &["list", "--accept-source-agreements", "--disable-interactivity"],
    )?;
    let raw_up = crate::modules::run_exe_silent(
        "winget",
        &["upgrade", "--accept-source-agreements", "--disable-interactivity"],
    )
    .unwrap_or_default();

    let mut upgrades = std::collections::HashMap::<String, String>::new();
    for line in raw_up.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() >= 4 && cols.iter().any(|c| c.contains('.')) {
            if let Some(id) = cols.iter().find(|c| c.contains('.') && !c.chars().all(|ch| ch.is_ascii_digit() || ch == '.')) {
                if let Some(avail) = cols.iter().rev().nth(1) {
                    upgrades.insert((*id).to_string(), (*avail).to_string());
                }
            }
        }
    }

    let mut apps = Vec::new();
    for line in raw_list.lines().skip(2) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('-') {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() < 3 {
            continue;
        }
        let id = parts[parts.len() - 2].to_string();
        let version = parts[parts.len() - 1].to_string();
        let name = parts[..parts.len() - 2].join(" ");
        let avail = upgrades.get(&id).cloned();
        let status = if avail.is_some() {
            AppStatus::Update
        } else {
            AppStatus::Ok
        };
        apps.push(InstalledApp {
            id,
            name,
            publisher: "winget".into(),
            category: "Application".into(),
            version,
            available_version: avail,
            source: "winget".into(),
            size_mb: 0,
            status,
            install_path: "Program Files".into(),
        });
        if apps.len() >= 80 {
            break;
        }
    }
    let updates_count = apps.iter().filter(|a| a.status == AppStatus::Update).count();
    Ok(AppsReport {
        mode: "windows-winget".into(),
        total: apps.len(),
        updates_count,
        apps,
    })
}

#[cfg(not(target_os = "windows"))]
pub fn list_apps() -> Result<AppsReport, String> {
    let upgraded = SIM_UPGRADED.lock().map(|g| g.clone()).unwrap_or_default();
    let removed = SIM_REMOVED.lock().map(|g| g.clone()).unwrap_or_default();

    let mut apps = vec![
        InstalledApp {
            id: "Microsoft.VisualStudioCode".into(),
            name: "Visual Studio Code".into(),
            publisher: "Microsoft".into(),
            category: "Développement".into(),
            version: "1.95.3".into(),
            available_version: Some("1.96.2".into()),
            source: "winget".into(),
            size_mb: 412,
            status: AppStatus::Update,
            install_path: "C:\\Users\\Werk\\AppData\\Local\\Programs\\Microsoft VS Code".into(),
        },
        InstalledApp {
            id: "7zip.7zip".into(),
            name: "7-Zip".into(),
            publisher: "Igor Pavlov".into(),
            category: "Utilitaires".into(),
            version: "24.08".into(),
            available_version: Some("24.09".into()),
            source: "winget".into(),
            size_mb: 6,
            status: AppStatus::Update,
            install_path: "C:\\Program Files\\7-Zip".into(),
        },
        InstalledApp {
            id: "Git.Git".into(),
            name: "Git for Windows".into(),
            publisher: "The Git Development Community".into(),
            category: "Développement".into(),
            version: "2.47.1".into(),
            available_version: None,
            source: "winget".into(),
            size_mb: 318,
            status: AppStatus::Ok,
            install_path: "C:\\Program Files\\Git".into(),
        },
        InstalledApp {
            id: "Microsoft.PowerToys".into(),
            name: "Microsoft PowerToys".into(),
            publisher: "Microsoft".into(),
            category: "Utilitaires".into(),
            version: "0.86.0".into(),
            available_version: Some("0.87.1".into()),
            source: "winget".into(),
            size_mb: 684,
            status: AppStatus::Update,
            install_path: "C:\\Program Files\\PowerToys".into(),
        },
        InstalledApp {
            id: "VideoLAN.VLC".into(),
            name: "VLC media player".into(),
            publisher: "VideoLAN".into(),
            category: "Média".into(),
            version: "3.0.21".into(),
            available_version: None,
            source: "winget".into(),
            size_mb: 162,
            status: AppStatus::Ok,
            install_path: "C:\\Program Files\\VideoLAN\\VLC".into(),
        },
        InstalledApp {
            id: "OBSProject.OBSStudio".into(),
            name: "OBS Studio".into(),
            publisher: "OBS Project".into(),
            category: "Média".into(),
            version: "30.2.3".into(),
            available_version: Some("31.0.0".into()),
            source: "winget".into(),
            size_mb: 510,
            status: AppStatus::Update,
            install_path: "C:\\Program Files\\obs-studio".into(),
        },
        InstalledApp {
            id: "Mozilla.Firefox".into(),
            name: "Mozilla Firefox".into(),
            publisher: "Mozilla".into(),
            category: "Navigation".into(),
            version: "134.0".into(),
            available_version: None,
            source: "winget".into(),
            size_mb: 245,
            status: AppStatus::Ok,
            install_path: "C:\\Program Files\\Mozilla Firefox".into(),
        },
        InstalledApp {
            id: "OpenJS.NodeJS.LTS".into(),
            name: "Node.js LTS".into(),
            publisher: "OpenJS Foundation".into(),
            category: "Développement".into(),
            version: "22.23.5".into(),
            available_version: None,
            source: "winget".into(),
            size_mb: 88,
            status: AppStatus::Ok,
            install_path: "C:\\Program Files\\nodejs".into(),
        },
    ];

    apps.retain(|a| !removed.contains(&a.id));
    for app in &mut apps {
        if upgraded.contains(&app.id) {
            if let Some(v) = app.available_version.take() {
                app.version = v;
            }
            app.status = AppStatus::Ok;
        }
    }

    let updates_count = apps.iter().filter(|a| a.status == AppStatus::Update).count();
    Ok(AppsReport {
        mode: "linux-simulation".into(),
        total: apps.len(),
        updates_count,
        apps,
    })
}

pub fn upgrade_app(app_id: &str) -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        crate::modules::run_exe_silent(
            "winget",
            &[
                "upgrade",
                "--id",
                app_id,
                "--exact",
                "--silent",
                "--accept-package-agreements",
                "--accept-source-agreements",
            ],
        )?;
        Ok(format!("{app_id} mis à jour via winget."))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(mut g) = SIM_UPGRADED.lock() {
            if !g.iter().any(|x| x == app_id) {
                g.push(app_id.to_string());
            }
        }
        Ok(format!("{app_id} mis à jour (simulation)."))
    }
}

pub fn upgrade_all_apps() -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        crate::modules::run_exe_silent(
            "winget",
            &[
                "upgrade",
                "--all",
                "--silent",
                "--accept-package-agreements",
                "--accept-source-agreements",
            ],
        )?;
        Ok("Toutes les applications winget ont été mises à jour.".into())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let rep = list_apps()?;
        if let Ok(mut g) = SIM_UPGRADED.lock() {
            for a in rep.apps {
                if a.status == AppStatus::Update && !g.contains(&a.id) {
                    g.push(a.id);
                }
            }
        }
        Ok("Toutes les mises à jour winget appliquées (simulation).".into())
    }
}

pub fn uninstall_app(app_id: &str) -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        crate::modules::run_exe_silent(
            "winget",
            &["uninstall", "--id", app_id, "--exact", "--silent"],
        )?;
        Ok(format!("{app_id} désinstallé proprement."))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(mut g) = SIM_REMOVED.lock() {
            if !g.iter().any(|x| x == app_id) {
                g.push(app_id.to_string());
            }
        }
        Ok(format!("{app_id} désinstallé (simulation)."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_and_upgrade_app() {
        let rep = list_apps().expect("list apps");
        assert!(rep.total >= 5);
        assert!(rep.updates_count >= 1);
        let msg = upgrade_app("7zip.7zip").expect("upgrade 7zip");
        assert!(msg.contains("7zip.7zip"));
    }
}
