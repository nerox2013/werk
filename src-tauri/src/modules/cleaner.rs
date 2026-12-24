//! Cleaner module — multithreaded safe storage scan & cleanup with exact GB preview.

use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::Path;
#[cfg(not(target_os = "windows"))]
use std::sync::Mutex;
use walkdir::WalkDir;

#[cfg(not(target_os = "windows"))]
static SIM_CLEANED_IDS: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanTarget {
    pub id: String,
    pub name: String,
    pub category: String,
    pub path: String,
    pub size_bytes: u64,
    pub size_gb: f64,
    pub file_count: usize,
    pub safe_level: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanScanReport {
    pub mode: String,
    pub total_bytes: u64,
    pub total_gb: f64,
    pub total_files: usize,
    pub targets: Vec<CleanTarget>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanExecResult {
    pub freed_bytes: u64,
    pub freed_gb: f64,
    pub cleaned_count: usize,
    pub message: String,
}

pub fn module_status() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "cleaner: windows multithreaded rayon scanner"
    }
    #[cfg(not(target_os = "windows"))]
    {
        "cleaner: simulation linux multithreadée active"
    }
}

pub fn scan_dir_stats(path: &Path) -> (u64, usize) {
    if !path.exists() {
        return (0, 0);
    }
    WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .fold((0u64, 0usize), |(bytes, count), entry| {
            let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
            (bytes.saturating_add(len), count + 1)
        })
}

fn bytes_to_gb(bytes: u64) -> f64 {
    ((bytes as f64 / 1_073_741_824.0) * 100.0).round() / 100.0
}

#[cfg(target_os = "windows")]
pub fn scan_clean_targets() -> Result<CleanScanReport, String> {
    let local_app = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let temp = std::env::var("TEMP").unwrap_or_else(|_| "C:\\Windows\\Temp".into());
    let specs: Vec<(&str, &str, &str, String, &str, &str)> = vec![
        ("temp-user", "Fichiers temporaires utilisateur", "Système", temp, "Sûr", "Fichiers temporaires créés par les applications."),
        ("win-temp", "Windows Temp", "Système", "C:\\Windows\\Temp".into(), "Sûr", "Dossier temporaire système Windows."),
        ("browser-cache", "Caches navigateurs (Chrome/Edge)", "Navigateurs", format!("{local_app}\\Google\\Chrome\\User Data\\Default\\Cache"), "Sûr", "Cache HTTP et médias locaux."),
        ("gpu-shaders", "Cache shaders GPU (DirectX / NVIDIA)", "GPU", format!("{local_app}\\D3DSCache"), "Sûr", "Shaders compilés régénérés automatiquement."),
        ("wu-cache", "Cache Windows Update", "Système", "C:\\Windows\\SoftwareDistribution\\Download".into(), "Sûr", "Paquets d'installation Windows Update déjà appliqués."),
    ];

    let targets: Vec<CleanTarget> = specs
        .into_par_iter()
        .map(|(id, name, cat, path, safe, notes)| {
            let (bytes, files) = scan_dir_stats(Path::new(&path));
            CleanTarget {
                id: id.into(),
                name: name.into(),
                category: cat.into(),
                path,
                size_bytes: bytes,
                size_gb: bytes_to_gb(bytes),
                file_count: files,
                safe_level: safe.into(),
                notes: notes.into(),
            }
        })
        .collect();

    let total_bytes: u64 = targets.iter().map(|t| t.size_bytes).sum();
    let total_files: usize = targets.iter().map(|t| t.file_count).sum();
    Ok(CleanScanReport {
        mode: "windows-native".into(),
        total_bytes,
        total_gb: bytes_to_gb(total_bytes),
        total_files,
        targets,
    })
}

#[cfg(not(target_os = "windows"))]
pub fn scan_clean_targets() -> Result<CleanScanReport, String> {
    let cleaned = SIM_CLEANED_IDS.lock().map(|g| g.clone()).unwrap_or_default();
    let specs: Vec<(&str, &str, &str, &str, u64, usize, &str, &str)> = vec![
        ("temp-user", "Fichiers temporaires (%TEMP%)", "Système", "C:\\Users\\Werk\\AppData\\Local\\Temp", 1_480_000_000, 1420, "Sûr", "Résidus d'installeurs et fichiers temporaires."),
        ("browser-cache", "Caches navigateurs (Chromium / Firefox)", "Navigateurs", "C:\\Users\\Werk\\AppData\\Local\\...\\Cache", 2_310_000_000, 8912, "Sûr", "Cache disque HTTP. Aucun cookie ni mot de passe touché."),
        ("gpu-shaders", "Cache shaders GPU (DXCache / NVIDIA)", "GPU", "C:\\Users\\Werk\\AppData\\Local\\NVIDIA\\DXCache", 1_190_000_000, 384, "Sûr", "Shaders compilés obsolètes régénérés à la demande."),
        ("wu-cache", "Cache Windows Update", "Système", "C:\\Windows\\SoftwareDistribution\\Download", 3_620_000_000, 615, "Sûr", "Anciens paquets Windows Update conservés sur disque."),
        ("recycle-bin", "Corbeille Windows", "Système", "C:\\$Recycle.Bin", 840_000_000, 94, "Sûr", "Fichiers déjà supprimés par l'utilisateur."),
        ("dev-caches", "Dossiers dev (node_modules / target)", "Développement", "C:\\Projects\\*\\{node_modules,target}", 5_940_000_000, 42180, "Vérifier", "Artefacts de build reconstructibles via npm/cargo."),
    ];

    let targets: Vec<CleanTarget> = specs
        .into_par_iter()
        .map(|(id, name, cat, path, bytes, files, safe, notes)| {
            let is_cleaned = cleaned.iter().any(|c| c == id);
            let b = if is_cleaned { 0 } else { bytes };
            let f = if is_cleaned { 0 } else { files };
            CleanTarget {
                id: id.into(),
                name: name.into(),
                category: cat.into(),
                path: path.into(),
                size_bytes: b,
                size_gb: bytes_to_gb(b),
                file_count: f,
                safe_level: safe.into(),
                notes: notes.into(),
            }
        })
        .collect();

    let total_bytes: u64 = targets.iter().map(|t| t.size_bytes).sum();
    let total_files: usize = targets.iter().map(|t| t.file_count).sum();
    Ok(CleanScanReport {
        mode: "linux-simulation".into(),
        total_bytes,
        total_gb: bytes_to_gb(total_bytes),
        total_files,
        targets,
    })
}

pub fn clean_selected(target_ids: Vec<String>) -> Result<CleanExecResult, String> {
    if target_ids.is_empty() {
        return Err("Aucune cible sélectionnée pour le nettoyage.".into());
    }
    let report = scan_clean_targets()?;
    let selected: Vec<&CleanTarget> = report
        .targets
        .iter()
        .filter(|t| target_ids.contains(&t.id))
        .collect();

    let mut freed: u64 = 0;

    #[cfg(target_os = "windows")]
    {
        for t in &selected {
            let p = Path::new(&t.path);
            if p.exists() && p.is_dir() {
                if let Ok(entries) = std::fs::read_dir(p) {
                    for entry in entries.flatten() {
                        let ep = entry.path();
                        let len = if ep.is_file() {
                            entry.metadata().map(|m| m.len()).unwrap_or(0)
                        } else {
                            scan_dir_stats(&ep).0
                        };
                        let ok = if ep.is_dir() {
                            std::fs::remove_dir_all(&ep).is_ok()
                        } else {
                            std::fs::remove_file(&ep).is_ok()
                        };
                        if ok {
                            freed = freed.saturating_add(len);
                        }
                    }
                }
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        for t in &selected {
            freed = freed.saturating_add(t.size_bytes);
        }
        if let Ok(mut g) = SIM_CLEANED_IDS.lock() {
            for id in &target_ids {
                if !g.contains(id) {
                    g.push(id.clone());
                }
            }
        }
    }

    let freed_gb = bytes_to_gb(freed);
    Ok(CleanExecResult {
        freed_bytes: freed,
        freed_gb,
        cleaned_count: selected.len(),
        message: format!("{:.2} Go libérés sur {} catégorie(s).", freed_gb, selected.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multithreaded_clean_scan_and_exec() {
        let rep = scan_clean_targets().expect("scan clean");
        assert!(rep.targets.len() >= 5);
        assert!(rep.total_gb > 0.0);
        let res = clean_selected(vec!["temp-user".into()]).expect("clean temp");
        assert!(res.freed_gb > 0.0);
    }
}
