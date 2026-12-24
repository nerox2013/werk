//! Network module — 1-click DNS switch, local open ports + process kill, latency test.

use crate::modules::audit;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

static SIM_DNS_PROFILE: Mutex<String> = Mutex::new(String::new());
#[cfg(not(target_os = "windows"))]
static SIM_KILLED_PIDS: Mutex<Vec<u32>> = Mutex::new(Vec::new());

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenPort {
    pub id: String,
    pub protocol: String,
    pub local_address: String,
    pub port: u16,
    pub pid: u32,
    pub process_name: String,
    pub state: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatencySample {
    pub target: String,
    pub label: String,
    pub latency_ms: Option<f32>,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkReport {
    pub mode: String,
    pub active_dns_profile: String,
    pub dns_servers: Vec<String>,
    pub adapter_name: String,
    pub open_ports_count: usize,
    pub ports: Vec<OpenPort>,
    pub latencies: Vec<LatencySample>,
}

pub fn module_status() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "network: windows NetTCPIP / DnsClient"
    }
    #[cfg(not(target_os = "windows"))]
    {
        "network: simulation linux active"
    }
}

fn dns_servers_for(profile: &str) -> Vec<String> {
    match profile {
        "cloudflare" => vec!["1.1.1.1".into(), "1.0.0.1".into()],
        "quad9" => vec!["9.9.9.9".into(), "149.112.112.112".into()],
        _ => vec!["Auto (DHCP)".into()],
    }
}

#[cfg(target_os = "windows")]
pub fn get_network_status() -> Result<NetworkReport, String> {
    let ps = r#"
$procs = @{}
Get-Process | ForEach-Object { $procs[$_.Id] = $_.ProcessName }
$ports = Get-NetTCPConnection -State Listen | Select-Object -First 60 | ForEach-Object {
    [PSCustomObject]@{
        id = "tcp_$($_.LocalPort)_$($_.OwningProcess)"
        protocol = 'TCP'
        local_address = $_.LocalAddress
        port = [int]$_.LocalPort
        pid = [int]$_.OwningProcess
        process_name = if ($procs[$_.OwningProcess]) { $procs[$_.OwningProcess] } else { 'System' }
        state = 'LISTEN'
        notes = "Port TCP local en écoute sur $($_.LocalAddress)."
    }
}
$ports | ConvertTo-Json -Depth 3 -Compress
"#;
    let raw = crate::modules::run_powershell_silent(ps).unwrap_or_default();
    let ports: Vec<OpenPort> = if raw.is_empty() || raw == "null" {
        Vec::new()
    } else if raw.starts_with('[') {
        serde_json::from_str(&raw).unwrap_or_default()
    } else {
        serde_json::from_str(&raw).map(|p| vec![p]).unwrap_or_default()
    };

    let profile = SIM_DNS_PROFILE
        .lock()
        .map(|g| if g.is_empty() { "auto".into() } else { g.clone() })
        .unwrap_or_else(|_| "auto".into());

    Ok(NetworkReport {
        mode: "windows-native".into(),
        active_dns_profile: profile.clone(),
        dns_servers: dns_servers_for(&profile),
        adapter_name: "Ethernet / Wi-Fi actif".into(),
        open_ports_count: ports.len(),
        ports,
        latencies: run_latency_test().unwrap_or_default(),
    })
}

#[cfg(not(target_os = "windows"))]
pub fn get_network_status() -> Result<NetworkReport, String> {
    let profile = SIM_DNS_PROFILE
        .lock()
        .map(|g| if g.is_empty() { "cloudflare".into() } else { g.clone() })
        .unwrap_or_else(|_| "cloudflare".into());
    let killed = SIM_KILLED_PIDS.lock().map(|g| g.clone()).unwrap_or_default();

    let mut ports = vec![
        OpenPort {
            id: "tcp-1420".into(),
            protocol: "TCP".into(),
            local_address: "127.0.0.1".into(),
            port: 1420,
            pid: 4812,
            process_name: "node (vite)".into(),
            state: "LISTEN".into(),
            notes: "Serveur de développement local Werk/Tauri.".into(),
        },
        OpenPort {
            id: "tcp-5432".into(),
            protocol: "TCP".into(),
            local_address: "127.0.0.1".into(),
            port: 5432,
            pid: 2104,
            process_name: "postgres.exe".into(),
            state: "LISTEN".into(),
            notes: "Instance locale PostgreSQL (loopback uniquement).".into(),
        },
        OpenPort {
            id: "tcp-445".into(),
            protocol: "TCP".into(),
            local_address: "0.0.0.0".into(),
            port: 445,
            pid: 4,
            process_name: "System (SMB)".into(),
            state: "LISTEN".into(),
            notes: "Partage de fichiers SMB Windows. À restreindre au réseau privé.".into(),
        },
        OpenPort {
            id: "tcp-3389".into(),
            protocol: "TCP".into(),
            local_address: "0.0.0.0".into(),
            port: 3389,
            pid: 1120,
            process_name: "svchost.exe (TermService)".into(),
            state: "LISTEN".into(),
            notes: "Bureau à distance (RDP) actif sur toutes les interfaces.".into(),
        },
        OpenPort {
            id: "udp-5353".into(),
            protocol: "UDP".into(),
            local_address: "0.0.0.0".into(),
            port: 5353,
            pid: 1844,
            process_name: "dnscache (mDNS)".into(),
            state: "OPEN".into(),
            notes: "Découverte réseau locale Multicast DNS.".into(),
        },
    ];
    ports.retain(|p| !killed.contains(&p.pid));

    Ok(NetworkReport {
        mode: "linux-simulation".into(),
        active_dns_profile: profile.clone(),
        dns_servers: dns_servers_for(&profile),
        adapter_name: "Intel Ethernet Controller I226-V (2.5 Gbps)".into(),
        open_ports_count: ports.len(),
        ports,
        latencies: vec![
            LatencySample {
                target: "1.1.1.1".into(),
                label: "Cloudflare DNS".into(),
                latency_ms: Some(9.4),
                status: "OK".into(),
            },
            LatencySample {
                target: "9.9.9.9".into(),
                label: "Quad9 Security".into(),
                latency_ms: Some(13.8),
                status: "OK".into(),
            },
            LatencySample {
                target: "8.8.8.8".into(),
                label: "Google DNS".into(),
                latency_ms: Some(11.2),
                status: "OK".into(),
            },
        ],
    })
}

pub fn switch_dns(profile: &str) -> Result<String, String> {
    let normalized = match profile {
        "cloudflare" | "quad9" | "auto" => profile,
        _ => return Err(format!("Profil DNS inconnu: {profile}")),
    };

    #[cfg(target_os = "windows")]
    {
        let script = match normalized {
            "cloudflare" => "Get-NetAdapter | Where-Object {$_.Status -eq 'Up'} | Set-DnsClientServerAddress -ServerAddresses ('1.1.1.1','1.0.0.1')",
            "quad9" => "Get-NetAdapter | Where-Object {$_.Status -eq 'Up'} | Set-DnsClientServerAddress -ServerAddresses ('9.9.9.9','149.112.112.112')",
            _ => "Get-NetAdapter | Where-Object {$_.Status -eq 'Up'} | Set-DnsClientServerAddress -ResetServerAddresses",
        };
        crate::modules::run_powershell_silent(script)?;
    }

    if let Ok(mut g) = SIM_DNS_PROFILE.lock() {
        *g = normalized.to_string();
    }
    audit::record("network", "DNS_SWITCH", normalized, &dns_servers_for(normalized).join(", "), "OK");
    Ok(format!("DNS basculé sur {normalized}."))
}

pub fn kill_process_by_pid(pid: u32) -> Result<String, String> {
    if pid <= 4 {
        return Err("Refus de terminer un processus noyau critique (PID <= 4).".into());
    }
    #[cfg(target_os = "windows")]
    {
        let pid_str = pid.to_string();
        crate::modules::run_exe_silent("taskkill", &["/PID", &pid_str, "/F"])?;
        audit::record("network", "KILL_PID", &pid_str, "Processus terminé via taskkill /F", "OK");
        Ok(format!("Processus PID {pid} terminé."))
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(mut g) = SIM_KILLED_PIDS.lock() {
            if !g.contains(&pid) {
                g.push(pid);
            }
        }
        audit::record("network", "KILL_PID", &pid.to_string(), "Processus terminé (simulation)", "OK");
        Ok(format!("Processus PID {pid} terminé (simulation)."))
    }
}

pub fn run_latency_test() -> Result<Vec<LatencySample>, String> {
    #[cfg(target_os = "windows")]
    {
        let targets = [
            ("1.1.1.1", "Cloudflare DNS"),
            ("9.9.9.9", "Quad9 Security"),
            ("8.8.8.8", "Google DNS"),
        ];
        let mut out = Vec::new();
        for (ip, label) in targets {
            let ps = format!("(Test-Connection -ComputerName {ip} -Count 1 -ErrorAction SilentlyContinue).Latency");
            let ms = crate::modules::run_powershell_silent(&ps)
                .ok()
                .and_then(|s| s.parse::<f32>().ok());
            out.push(LatencySample {
                target: ip.into(),
                label: label.into(),
                latency_ms: ms,
                status: if ms.is_some() { "OK".into() } else { "TIMEOUT".into() },
            });
        }
        Ok(out)
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(vec![
            LatencySample {
                target: "1.1.1.1".into(),
                label: "Cloudflare DNS".into(),
                latency_ms: Some(8.7),
                status: "OK".into(),
            },
            LatencySample {
                target: "9.9.9.9".into(),
                label: "Quad9 Security".into(),
                latency_ms: Some(12.9),
                status: "OK".into(),
            },
            LatencySample {
                target: "8.8.8.8".into(),
                label: "Google DNS".into(),
                latency_ms: Some(10.5),
                status: "OK".into(),
            },
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dns_switch_latency_and_kill() {
        switch_dns("quad9").expect("switch dns");
        let rep = get_network_status().expect("net status");
        assert_eq!(rep.active_dns_profile, "quad9");
        assert_eq!(rep.dns_servers[0], "9.9.9.9");
        let lat = run_latency_test().expect("latency");
        assert_eq!(lat.len(), 3);
        assert!(kill_process_by_pid(4).is_err());
        kill_process_by_pid(4812).expect("kill non-system pid");
    }
}
