//! Audit Log & Diagnostic Export module — persistent local JSONL log and system report.

use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

static AUDIT_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub timestamp: String,
    pub module: String,
    pub action: String,
    pub target: String,
    pub detail: String,
    pub status: String,
}

fn log_path() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| "C:\\WerkBackups".into());
        PathBuf::from(base).join("Werk").join("history.jsonl")
    }
    #[cfg(not(target_os = "windows"))]
    {
        PathBuf::from("/tmp/werk-history.jsonl")
    }
}

fn now_iso_utc() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Compact UTC timestamp YYYY-MM-DD HH:MM:SS without extra crate
    let days = (secs / 86400) as i64;
    let rem = secs % 86400;
    let h = rem / 3600;
    let m = (rem % 3600) / 60;
    let s = rem % 60;
    let (y, mo, d) = civil_from_days(days);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{m:02}:{s:02}Z")
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    (y, m, d)
}

pub fn record(module: &str, action: &str, target: &str, detail: &str, status: &str) {
    let entry = AuditEntry {
        timestamp: now_iso_utc(),
        module: module.to_string(),
        action: action.to_string(),
        target: target.to_string(),
        detail: detail.to_string(),
        status: status.to_string(),
    };
    let _guard = AUDIT_LOCK.lock();
    let path = log_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(line) = serde_json::to_string(&entry) {
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(file, "{line}");
        }
    }
}

pub fn list_entries(limit: usize) -> Vec<AuditEntry> {
    let _guard = AUDIT_LOCK.lock();
    let path = log_path();
    let Ok(content) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let mut entries: Vec<AuditEntry> = content
        .lines()
        .filter_map(|l| serde_json::from_str::<AuditEntry>(l).ok())
        .collect();
    entries.reverse();
    entries.truncate(limit);
    entries
}

pub fn clear_entries() -> Result<String, String> {
    let _guard = AUDIT_LOCK.lock();
    let path = log_path();
    if path.exists() {
        fs::remove_file(&path).map_err(|e| format!("Impossible d'effacer l'historique: {e}"))?;
    }
    Ok("Journal d'opérations effacé.".into())
}

pub fn export_diagnostic_markdown() -> Result<String, String> {
    use crate::modules::{apps, cleaner, drivr, network, startup};

    let d_rep = drivr::scan_devices().ok();
    let a_rep = apps::list_apps().ok();
    let c_rep = cleaner::scan_clean_targets(Vec::new()).ok();
    let s_rep = startup::list_startup_entries().ok();
    let n_rep = network::get_network_status().ok();
    let logs = list_entries(20);

    let mut md = String::new();
    md.push_str("# Werk v0.3.0 — Rapport Diagnostic Système\n");
    md.push_str(&format!("Généré le : `{}`\n\n", now_iso_utc()));

    if let Some(d) = d_rep {
        md.push_str(&format!(
            "## Drivr ({}) — {} périphériques ({} erreur(s), {} MAJ, {} ancien(s))\n",
            d.mode, d.total, d.error_count, d.update_count, d.old_count
        ));
        for dev in d.devices.iter().filter(|x| x.status != drivr::DriverStatus::Ok) {
            md.push_str(&format!(
                "- **{:?}** `{}` — {} (`{}`)\n",
                dev.status, dev.name, dev.version, dev.hardware_id
            ));
        }
        md.push('\n');
    }

    if let Some(a) = a_rep {
        md.push_str(&format!(
            "## Apps ({}) — {} paquets ({} MAJ dispo)\n",
            a.mode, a.total, a.updates_count
        ));
        for app in a.apps.iter().filter(|x| x.status == apps::AppStatus::Update) {
            md.push_str(&format!(
                "- `{}` : {} → {}\n",
                app.id,
                app.version,
                app.available_version.as_deref().unwrap_or("—")
            ));
        }
        md.push('\n');
    }

    if let Some(c) = c_rep {
        md.push_str(&format!(
            "## Clean — {:.2} Go récupérables ({} fichiers)\n\n",
            c.total_gb, c.total_files
        ));
    }

    if let Some(s) = s_rep {
        md.push_str(&format!(
            "## Boot — {} entrées ({} actives, {} impact élevé)\n\n",
            s.total, s.enabled_count, s.high_impact_count
        ));
    }

    if let Some(n) = n_rep {
        md.push_str(&format!(
            "## Réseau — DNS `{}` ({}) · {} ports ouverts\n",
            n.active_dns_profile,
            n.dns_servers.join(", "),
            n.open_ports_count
        ));
        for p in n.ports.iter().filter(|x| x.local_address == "0.0.0.0") {
            md.push_str(&format!(
                "- Exposé `0.0.0.0:{}` ({}) — `{}` (PID {})\n",
                p.port, p.protocol, p.process_name, p.pid
            ));
        }
        md.push('\n');
    }

    md.push_str("## Journal récent\n");
    if logs.is_empty() {
        md.push_str("- Aucune opération enregistrée.\n");
    } else {
        for e in logs {
            md.push_str(&format!(
                "- `{}` [{}] **{}** `{}` — {}\n",
                e.timestamp, e.module, e.action, e.target, e.detail
            ));
        }
    }

    Ok(md)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_and_list_work() {
        record("test", "ACTION", "target-1", "détail test", "OK");
        let list = list_entries(10);
        assert!(list.iter().any(|e| e.target == "target-1"));
    }
}
