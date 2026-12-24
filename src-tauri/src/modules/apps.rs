//! Apps module — winget package inventory (column-aligned parser), upgrades, and clean uninstall.

use crate::modules::audit;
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

#[cfg(any(target_os = "windows", test))]
fn parse_winget_columns(raw: &str) -> Vec<Vec<String>> {
    let lines: Vec<&str> = raw.lines().collect();
    let Some(sep_idx) = lines.iter().position(|l| l.trim().starts_with("---")) else {
        return Vec::new();
    };
    if sep_idx == 0 {
        return Vec::new();
    }
    let header = lines[sep_idx - 1];
    // Locate column start indices from header word boundaries
    let mut starts = Vec::new();
    let mut in_space = true;
    for (idx, ch) in header.char_indices() {
        if !ch.is_whitespace() && in_space {
            starts.push(idx);
            in_space = false;
        } else if ch.is_whitespace() {
            in_space = true;
        }
    }
    if starts.len() < 3 {
        return Vec::new();
    }

    let mut rows = Vec::new();
    for line in &lines[sep_idx + 1..] {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.ends_with("upgrades available.") || trimmed.starts_with("The following") {
            continue;
        }
        let mut cols = Vec::with_capacity(starts.len());
        for i in 0..starts.len() {
            let s = starts[i];
            let e = starts.get(i + 1).copied().unwrap_or(line.len());
            if s < line.len() {
                let end = e.min(line.len());
                cols.push(line[s..end].trim().to_string());
            } else {
                cols.push(String::new());
            }
        }
        if !cols[0].is_empty() && !cols[1].is_empty() {
            rows.push(cols);
        }
    }
    rows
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
    for cols in parse_winget_columns(&raw_up) {
        if cols.len() >= 4 && !cols[3].is_empty() {
            upgrades.insert(cols[1].clone(), cols[3].clone());
        }
    }

    let mut apps = Vec::new();
    for cols in parse_winget_columns(&raw_list) {
        let name = cols[0].clone();
        let id = cols[1].clone();
        let version = cols.get(2).cloned().unwrap_or_else(|| "—".into());
        let source = cols.last().cloned().filter(|s| !s.is_empty()).unwrap_or_else(|| "winget".into());
        let avail = upgrades.get(&id).cloned();
        let status = if avail.is_some() { AppStatus::Update } else { AppStatus::Ok };
        apps.push(InstalledApp {
            id,
            name,
            publisher: source.clone(),
            category: "Application".into(),
            version,
            available_version: avail,
            source,
            size_mb: 0,
            status,
            install_path: "Program Files".into(),
        });
        if apps.len() >= 100 {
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
        audit::record("apps", "UPGRADE", app_id, "Mise à jour via winget", "OK");
        Ok(format!("{app_id} mis à jour via winget."))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(mut g) = SIM_UPGRADED.lock() {
            if !g.iter().any(|x| x == app_id) {
                g.push(app_id.to_string());
            }
        }
        audit::record("apps", "UPGRADE", app_id, "Mise à jour winget simulée", "OK");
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
        audit::record("apps", "UPGRADE_ALL", "winget", "Toutes les applications mises à jour", "OK");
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
        audit::record("apps", "UPGRADE_ALL", "winget", "Mises à jour globales simulées", "OK");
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
        audit::record("apps", "UNINSTALL", app_id, "Désinstallation via winget", "OK");
        Ok(format!("{app_id} désinstallé proprement."))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(mut g) = SIM_REMOVED.lock() {
            if !g.iter().any(|x| x == app_id) {
                g.push(app_id.to_string());
            }
        }
        audit::record("apps", "UNINSTALL", app_id, "Désinstallation simulée", "OK");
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

    #[test]
    fn winget_column_parser_handles_spaces() {
        let sample = "\
Name                     Id                           Version  Available  Source
--------------------------------------------------------------------------------
Visual Studio Code       Microsoft.VisualStudioCode   1.95.3   1.96.2     winget
7-Zip 24.08 (x64)        7zip.7zip                    24.08    24.09      winget
";
        let rows = parse_winget_columns(sample);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0][0], "Visual Studio Code");
        assert_eq!(rows[0][1], "Microsoft.VisualStudioCode");
        assert_eq!(rows[0][3], "1.96.2");
    }
}
