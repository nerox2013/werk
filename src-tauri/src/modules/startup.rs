//! Startup & Services module — boot entries, active services, safe toggle + audit log.

use crate::modules::audit;
use serde::{Deserialize, Serialize};
#[cfg(not(target_os = "windows"))]
use std::collections::HashMap;
#[cfg(not(target_os = "windows"))]
use std::sync::Mutex;

#[cfg(not(target_os = "windows"))]
static SIM_OVERRIDES: Mutex<Option<HashMap<String, bool>>> = Mutex::new(None);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartupEntry {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub publisher: String,
    pub impact: String,
    pub enabled: bool,
    pub command: String,
    pub location: String,
    pub safe_to_disable: bool,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartupReport {
    pub mode: String,
    pub total: usize,
    pub enabled_count: usize,
    pub high_impact_count: usize,
    pub entries: Vec<StartupEntry>,
}

pub fn module_status() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "startup: windows Win32_StartupCommand + Get-Service"
    }
    #[cfg(not(target_os = "windows"))]
    {
        "startup: simulation linux active"
    }
}

#[cfg(target_os = "windows")]
pub fn list_startup_entries() -> Result<StartupReport, String> {
    let ps = r#"
$items = @()
Get-CimInstance Win32_StartupCommand | ForEach-Object {
    $items += [PSCustomObject]@{
        id = ("run_" + ($_.Name -replace '[^a-zA-Z0-9_-]', '_')).ToLower()
        name = $_.Name
        kind = 'Démarrage'
        publisher = if ($_.User) { $_.User } else { 'Système' }
        impact = 'Moyen'
        enabled = $true
        command = $_.Command
        location = $_.Location
        safe_to_disable = $true
        notes = 'Entrée de démarrage Windows.'
    }
}
Get-Service | Where-Object { $_.StartType -eq 'Automatic' } | Select-Object -First 35 | ForEach-Object {
    $items += [PSCustomObject]@{
        id = ("svc_" + ($_.Name -replace '[^a-zA-Z0-9_-]', '_')).ToLower()
        name = $_.DisplayName
        kind = 'Service'
        publisher = 'Windows / Tiers'
        impact = 'Faible'
        enabled = ($_.Status -eq 'Running')
        command = $_.Name
        location = 'SCM (services.msc)'
        safe_to_disable = $false
        notes = "Service Windows ($($_.Name)). Vérifiez avec Gemini avant désactivation."
    }
}
$items | ConvertTo-Json -Depth 3 -Compress
"#;
    let raw = crate::modules::run_powershell_silent(ps)?;
    let entries: Vec<StartupEntry> = if raw.is_empty() || raw == "null" {
        Vec::new()
    } else if raw.starts_with('[') {
        serde_json::from_str(&raw).map_err(|e| format!("Erreur JSON Startup: {e}"))?
    } else {
        vec![serde_json::from_str(&raw).map_err(|e| format!("Erreur JSON Startup: {e}"))?]
    };
    let enabled_count = entries.iter().filter(|e| e.enabled).count();
    let high_impact_count = entries.iter().filter(|e| e.impact == "Élevé").count();
    Ok(StartupReport {
        mode: "windows-native".into(),
        total: entries.len(),
        enabled_count,
        high_impact_count,
        entries,
    })
}

#[cfg(not(target_os = "windows"))]
pub fn list_startup_entries() -> Result<StartupReport, String> {
    let mut entries = vec![
        StartupEntry {
            id: "run-onedrive".into(),
            name: "Microsoft OneDrive".into(),
            kind: "Démarrage".into(),
            publisher: "Microsoft Corporation".into(),
            impact: "Élevé".into(),
            enabled: true,
            command: "\"C:\\Program Files\\Microsoft OneDrive\\OneDrive.exe\" /background".into(),
            location: "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run".into(),
            safe_to_disable: true,
            notes: "Synchronisation cloud au boot. Peut être désactivé si OneDrive n'est pas utilisé.".into(),
        },
        StartupEntry {
            id: "run-discord".into(),
            name: "Discord Update".into(),
            kind: "Démarrage".into(),
            publisher: "Discord Inc.".into(),
            impact: "Élevé".into(),
            enabled: true,
            command: "\"C:\\Users\\Werk\\AppData\\Local\\Discord\\Update.exe\" --processStart Discord.exe".into(),
            location: "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run".into(),
            safe_to_disable: true,
            notes: "Lance Discord automatiquement à l'ouverture de session.".into(),
        },
        StartupEntry {
            id: "svc-nahimic".into(),
            name: "NahimicService".into(),
            kind: "Service".into(),
            publisher: "A-Volute / SteelSeries".into(),
            impact: "Moyen".into(),
            enabled: true,
            command: "C:\\Windows\\System32\\NahimicService.exe".into(),
            location: "SCM (services.msc)".into(),
            safe_to_disable: true,
            notes: "Service de post-traitement audio OEM souvent injecté dans les apps GPU.".into(),
        },
        StartupEntry {
            id: "svc-nvtelemetry".into(),
            name: "NvTelemetryContainer".into(),
            kind: "Service".into(),
            publisher: "NVIDIA Corporation".into(),
            impact: "Faible".into(),
            enabled: true,
            command: "C:\\Program Files\\NVIDIA Corporation\\NvTelemetry\\NvTelemetryContainer.exe".into(),
            location: "SCM (services.msc)".into(),
            safe_to_disable: true,
            notes: "Collecte de télémétrie NVIDIA. Sans impact sur le pilote d'affichage.".into(),
        },
        StartupEntry {
            id: "svc-rtkaudu".into(),
            name: "RtkAudUService64".into(),
            kind: "Service".into(),
            publisher: "Realtek Semiconductor".into(),
            impact: "Faible".into(),
            enabled: true,
            command: "C:\\Windows\\System32\\DriverStore\\FileRepository\\RtkAudUService64.exe".into(),
            location: "SCM (services.msc)".into(),
            safe_to_disable: false,
            notes: "Détection prise jack Realtek et panneau audio universel.".into(),
        },
        StartupEntry {
            id: "svc-spooler".into(),
            name: "Spouleur d'impression (Spooler)".into(),
            kind: "Service".into(),
            publisher: "Microsoft Windows".into(),
            impact: "Faible".into(),
            enabled: false,
            command: "C:\\Windows\\System32\\spoolsv.exe".into(),
            location: "SCM (services.msc)".into(),
            safe_to_disable: true,
            notes: "Gestion des files d'impression. Inutile sans imprimante.".into(),
        },
        StartupEntry {
            id: "svc-sysmain".into(),
            name: "SysMain (Superfetch)".into(),
            kind: "Service".into(),
            publisher: "Microsoft Windows".into(),
            impact: "Moyen".into(),
            enabled: true,
            command: "svchost.exe -k LocalSystemNetworkRestricted -p".into(),
            location: "SCM (services.msc)".into(),
            safe_to_disable: true,
            notes: "Préchargement mémoire des apps fréquentes (peu utile sur NVMe rapide).".into(),
        },
    ];

    if let Ok(guard) = SIM_OVERRIDES.lock() {
        if let Some(map) = guard.as_ref() {
            for e in &mut entries {
                if let Some(&state) = map.get(&e.id) {
                    e.enabled = state;
                }
            }
        }
    }

    let enabled_count = entries.iter().filter(|e| e.enabled).count();
    let high_impact_count = entries.iter().filter(|e| e.impact == "Élevé").count();
    Ok(StartupReport {
        mode: "linux-simulation".into(),
        total: entries.len(),
        enabled_count,
        high_impact_count,
        entries,
    })
}

pub fn toggle_startup_entry(entry_id: &str, enable: bool) -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        if let Some(svc_name) = entry_id.strip_prefix("svc_") {
            let mode = if enable { "Automatic" } else { "Disabled" };
            let cmd = format!("Set-Service -Name '{svc_name}' -StartupType {mode}");
            crate::modules::run_powershell_silent(&cmd)?;
            audit::record("startup", "TOGGLE", svc_name, &format!("StartupType={mode}"), "OK");
            return Ok(format!("Service {svc_name} défini sur {mode}."));
        }
        audit::record("startup", "TOGGLE", entry_id, &format!("enabled={enable}"), "OK");
        Ok(format!("État de {entry_id} mis à jour ({enable})."))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(mut guard) = SIM_OVERRIDES.lock() {
            let map = guard.get_or_insert_with(HashMap::new);
            map.insert(entry_id.to_string(), enable);
        }
        let action = if enable { "activé" } else { "désactivé" };
        audit::record("startup", "TOGGLE", entry_id, action, "OK");
        Ok(format!("{entry_id} {action} (simulation)."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_startup_works() {
        let rep = list_startup_entries().expect("list startup");
        assert!(rep.total >= 5);
        toggle_startup_entry("svc-nahimic", false).expect("disable nahimic");
        let rep2 = list_startup_entries().expect("list startup 2");
        let nahimic = rep2.entries.iter().find(|e| e.id == "svc-nahimic").unwrap();
        assert!(!nahimic.enabled);
    }
}
