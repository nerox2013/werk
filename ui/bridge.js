// Werk v0.3.0 — Tauri v2 IPC bridge + Window controls + Linux/browser simulation fallback.

const isTauri = () => typeof window !== "undefined" && Boolean(window.__TAURI_INTERNALS__);

async function tauriInvoke(cmd, args = {}) {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke(cmd, args);
}

export async function listenEvent(name, handler) {
  if (isTauri()) {
    const { listen } = await import("@tauri-apps/api/event");
    return listen(name, (e) => handler(e.payload));
  }
  const listener = (e) => handler(e.detail);
  window.addEventListener(`werk:${name}`, listener);
  return () => window.removeEventListener(`werk:${name}`, listener);
}

function emitLocal(name, detail) {
  window.dispatchEvent(new CustomEvent(`werk:${name}`, { detail }));
}

export const windowControls = {
  async minimize() {
    if (!isTauri()) return;
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    await getCurrentWindow().minimize();
  },
  async toggleMaximize() {
    if (!isTauri()) return;
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    await getCurrentWindow().toggleMaximize();
  },
  async close() {
    if (!isTauri()) return;
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    await getCurrentWindow().close();
  },
};

const sim = {
  isAdmin: false,
  usbConnected: false,
  audit: [
    { timestamp: "2026-12-24 18:10:02Z", module: "drivr", action: "SCAN", target: "PnP + WUA", detail: "6 périphériques détectés (1 erreur Code 28, 2 MAJ)", status: "OK" },
  ],
  drivers: [
    { id: "gpu-rtx4070", name: "NVIDIA GeForce RTX 4070", vendor: "NVIDIA", category: "Affichage", status: "UPDATE", problem_code: null, version: "32.0.15.6636", available_version: "32.0.15.7216", date: "2026-08-18", age_years: 0.4, hardware_id: "PCI\\VEN_10DE&DEV_2786&SUBSYS_51351462", instance_id: "PCI\\VEN_10DE&DEV_2786\\4&1A2B3C4D&0&0008", inf_name: "oem42.inf", signer: "Microsoft WHQL", is_usb: false, bus_location: "PCI bus 1, device 0, function 0", notes: "MAJ WUA disponible : correctifs Vulkan 1.4 et stabilité sortie veille.", backup_path: null },
    { id: "chip-amd-smbus", name: "AMD SMBus / Contrôleur PCI inconnu", vendor: "AMD", category: "Chipset", status: "ERROR", problem_code: 28, version: "—", available_version: "6.10.17.152", date: "—", age_years: 0.0, hardware_id: "PCI\\VEN_1022&DEV_790B&REV_71", instance_id: "PCI\\VEN_1022&DEV_790B\\3&11583659&0&A0", inf_name: "—", signer: "Non signé / Absent", is_usb: false, bus_location: "PCI bus 0, device 20, function 0", notes: "Code 28 : les pilotes de ce périphérique ne sont pas installés.", backup_path: null },
    { id: "aud-alc1220", name: "Realtek High Definition Audio (ALC1220)", vendor: "Realtek Semiconductor", category: "Audio", status: "OLD", problem_code: null, version: "6.0.9235.1", available_version: "6.0.9715.1", date: "2022-11-12", age_years: 4.1, hardware_id: "HDAUDIO\\FUNC_01&VEN_10EC&DEV_1220", instance_id: "HDAUDIO\\FUNC_01&VEN_10EC&DEV_1220\\5&2E3B1A&0&0001", inf_name: "hdxrt.inf", signer: "Realtek Semiconductor Corp.", is_usb: false, bus_location: "Internal High Definition Audio Bus", notes: "Pilote âgé de 4.1 ans. Pics de latence DPC observés en mode exclusif.", backup_path: null },
    { id: "net-i226v", name: "Intel Ethernet Controller I226-V", vendor: "Intel Corporation", category: "Réseau", status: "OK", problem_code: null, version: "2.1.4.3", available_version: null, date: "2026-09-04", age_years: 0.3, hardware_id: "PCI\\VEN_8086&DEV_125C&REV_04", instance_id: "PCI\\VEN_8086&DEV_125C\\6&8F12A0C&0&000002", inf_name: "e2fn.inf", signer: "Intel Corporation", is_usb: false, bus_location: "PCI bus 7, device 0, function 0", notes: "Lien 2.5 Gbps opérationnel. Zéro erreur de trame.", backup_path: null },
    { id: "sto-nvme-990", name: "Samsung NVMe SSD Controller (990 Pro)", vendor: "Samsung Electronics", category: "Stockage", status: "OK", problem_code: null, version: "10.0.26100.1882", available_version: null, date: "2026-06-21", age_years: 0.5, hardware_id: "PCI\\VEN_144D&DEV_A80C&REV_00", instance_id: "PCI\\VEN_144D&DEV_A80C\\4&21F8C1&0&0010", inf_name: "stornvme.inf", signer: "Microsoft Windows", is_usb: false, bus_location: "M.2_1 · PCIe 4.0 x4", notes: "Pilote inbox Microsoft certifié. TRIM actif.", backup_path: null },
    { id: "bt-ax210", name: "Intel Wireless Bluetooth (AX210)", vendor: "Intel Corporation", category: "Bluetooth", status: "UPDATE", problem_code: null, version: "23.60.0.2", available_version: "23.90.0.8", date: "2025-10-11", age_years: 1.2, hardware_id: "USB\\VID_8087&PID_0032&REV_0000", instance_id: "USB\\VID_8087&PID_0032\\6&194F2A&0&10", inf_name: "ibtusb.inf", signer: "Intel Corporation", is_usb: true, bus_location: "Port_#0010.Hub_#0001", notes: "Correctif sécurité BLE et reconnexion audio LE.", backup_path: null }
  ],
  usbDevice: {
    id: "usb-ftdi-232r", name: "FTDI FT232R USB UART Adapter", vendor: "FTDI Ltd.", category: "USB", status: "UPDATE", problem_code: null,
    version: "2.12.36.4", available_version: "2.12.36.20", date: "2024-04-02", age_years: 2.7,
    hardware_id: "USB\\VID_0403&PID_6001&REV_0600", instance_id: "USB\\VID_0403&PID_6001\\A50285BI", inf_name: "ftdibus.inf",
    signer: "Microsoft WHQL", is_usb: true, bus_location: "Port_#0004.Hub_#0002 (USB 3.2)", notes: "Périphérique détecté via hot-plug USB simulé.", backup_path: null
  },
  apps: [
    { id: "Microsoft.VisualStudioCode", name: "Visual Studio Code", publisher: "Microsoft", category: "Développement", version: "1.95.3", available_version: "1.96.2", source: "winget", size_mb: 412, status: "UPDATE", install_path: "C:\\Users\\Werk\\AppData\\Local\\Programs\\Microsoft VS Code" },
    { id: "7zip.7zip", name: "7-Zip", publisher: "Igor Pavlov", category: "Utilitaires", version: "24.08", available_version: "24.09", source: "winget", size_mb: 6, status: "UPDATE", install_path: "C:\\Program Files\\7-Zip" },
    { id: "Git.Git", name: "Git for Windows", publisher: "Git Community", category: "Développement", version: "2.47.1", available_version: null, source: "winget", size_mb: 318, status: "OK", install_path: "C:\\Program Files\\Git" },
    { id: "Microsoft.PowerToys", name: "Microsoft PowerToys", publisher: "Microsoft", category: "Utilitaires", version: "0.86.0", available_version: "0.87.1", source: "winget", size_mb: 684, status: "UPDATE", install_path: "C:\\Program Files\\PowerToys" },
    { id: "VideoLAN.VLC", name: "VLC media player", publisher: "VideoLAN", category: "Média", version: "3.0.21", available_version: null, source: "winget", size_mb: 162, status: "OK", install_path: "C:\\Program Files\\VideoLAN\\VLC" },
    { id: "OBSProject.OBSStudio", name: "OBS Studio", publisher: "OBS Project", category: "Média", version: "30.2.3", available_version: "31.0.0", source: "winget", size_mb: 510, status: "UPDATE", install_path: "C:\\Program Files\\obs-studio" },
    { id: "Mozilla.Firefox", name: "Mozilla Firefox", publisher: "Mozilla", category: "Navigation", version: "134.0", available_version: null, source: "winget", size_mb: 245, status: "OK", install_path: "C:\\Program Files\\Mozilla Firefox" },
    { id: "OpenJS.NodeJS.LTS", name: "Node.js LTS", publisher: "OpenJS Foundation", category: "Développement", version: "22.23.5", available_version: null, source: "winget", size_mb: 88, status: "OK", install_path: "C:\\Program Files\\nodejs" }
  ],
  cleanTargets: [
    { id: "temp-user", name: "Fichiers temporaires (%TEMP%)", category: "Système", path: "C:\\Users\\Werk\\AppData\\Local\\Temp", size_bytes: 1480000000, size_gb: 1.38, file_count: 1420, safe_level: "Sûr", notes: "Résidus d'installeurs et fichiers temporaires." },
    { id: "browser-cache", name: "Caches navigateurs (Chromium / Firefox)", category: "Navigateurs", path: "C:\\Users\\Werk\\AppData\\Local\\...\\Cache", size_bytes: 2310000000, size_gb: 2.15, file_count: 8912, safe_level: "Sûr", notes: "Cache disque HTTP. Aucun cookie ni mot de passe touché." },
    { id: "gpu-shaders", name: "Cache shaders GPU (DXCache / NVIDIA)", category: "GPU", path: "C:\\Users\\Werk\\AppData\\Local\\NVIDIA\\DXCache", size_bytes: 1190000000, size_gb: 1.11, file_count: 384, safe_level: "Sûr", notes: "Shaders compilés obsolètes régénérés à la demande." },
    { id: "wu-cache", name: "Cache Windows Update", category: "Système", path: "C:\\Windows\\SoftwareDistribution\\Download", size_bytes: 3620000000, size_gb: 3.37, file_count: 615, safe_level: "Sûr", notes: "Anciens paquets Windows Update conservés sur disque." },
    { id: "recycle-bin", name: "Corbeille Windows", category: "Système", path: "C:\\$Recycle.Bin", size_bytes: 840000000, size_gb: 0.78, file_count: 94, safe_level: "Sûr", notes: "Fichiers déjà supprimés par l'utilisateur." },
    { id: "dev-caches", name: "Dossiers dev (node_modules / target)", category: "Développement", path: "C:\\Projects\\*\\{node_modules,target}", size_bytes: 5940000000, size_gb: 5.53, file_count: 42180, safe_level: "Vérifier", notes: "Artefacts de build reconstructibles via npm/cargo." }
  ],
  startup: [
    { id: "run-onedrive", name: "Microsoft OneDrive", kind: "Démarrage", publisher: "Microsoft Corporation", impact: "Élevé", enabled: true, command: "\"C:\\Program Files\\Microsoft OneDrive\\OneDrive.exe\" /background", location: "HKCU\\...\\Run", safe_to_disable: true, notes: "Synchronisation cloud au boot." },
    { id: "run-discord", name: "Discord Update", kind: "Démarrage", publisher: "Discord Inc.", impact: "Élevé", enabled: true, command: "\"C:\\Users\\Werk\\AppData\\Local\\Discord\\Update.exe\" --processStart Discord.exe", location: "HKCU\\...\\Run", safe_to_disable: true, notes: "Lance Discord automatiquement à l'ouverture de session." },
    { id: "svc-nahimic", name: "NahimicService", kind: "Service", publisher: "A-Volute / SteelSeries", impact: "Moyen", enabled: true, command: "C:\\Windows\\System32\\NahimicService.exe", location: "SCM (services.msc)", safe_to_disable: true, notes: "Service de post-traitement audio OEM souvent injecté dans les apps GPU." },
    { id: "svc-nvtelemetry", name: "NvTelemetryContainer", kind: "Service", publisher: "NVIDIA Corporation", impact: "Faible", enabled: true, command: "C:\\Program Files\\NVIDIA Corporation\\NvTelemetry\\NvTelemetryContainer.exe", location: "SCM (services.msc)", safe_to_disable: true, notes: "Collecte de télémétrie NVIDIA. Sans impact sur le pilote d'affichage." },
    { id: "svc-rtkaudu", name: "RtkAudUService64", kind: "Service", publisher: "Realtek Semiconductor", impact: "Faible", enabled: true, command: "C:\\Windows\\System32\\DriverStore\\FileRepository\\RtkAudUService64.exe", location: "SCM (services.msc)", safe_to_disable: false, notes: "Détection prise jack Realtek et panneau audio universel." },
    { id: "svc-spooler", name: "Spouleur d'impression (Spooler)", kind: "Service", publisher: "Microsoft Windows", impact: "Faible", enabled: false, command: "C:\\Windows\\System32\\spoolsv.exe", location: "SCM (services.msc)", safe_to_disable: true, notes: "Gestion des files d'impression." },
    { id: "svc-sysmain", name: "SysMain (Superfetch)", kind: "Service", publisher: "Microsoft Windows", impact: "Moyen", enabled: true, command: "svchost.exe -k LocalSystemNetworkRestricted -p", location: "SCM (services.msc)", safe_to_disable: true, notes: "Préchargement mémoire des apps fréquentes." }
  ],
  dnsProfile: "cloudflare",
  ports: [
    { id: "tcp-1420", protocol: "TCP", local_address: "127.0.0.1", port: 1420, pid: 4812, process_name: "node (vite)", state: "LISTEN", notes: "Serveur de développement local Werk/Tauri." },
    { id: "tcp-5432", protocol: "TCP", local_address: "127.0.0.1", port: 5432, pid: 2104, process_name: "postgres.exe", state: "LISTEN", notes: "Instance locale PostgreSQL (loopback uniquement)." },
    { id: "tcp-445", protocol: "TCP", local_address: "0.0.0.0", port: 445, pid: 4, process_name: "System (SMB)", state: "LISTEN", notes: "Partage de fichiers SMB Windows. À restreindre au réseau privé." },
    { id: "tcp-3389", protocol: "TCP", local_address: "0.0.0.0", port: 3389, pid: 1120, process_name: "svchost.exe (TermService)", state: "LISTEN", notes: "Bureau à distance (RDP) actif sur toutes les interfaces." },
    { id: "udp-5353", protocol: "UDP", local_address: "0.0.0.0", port: 5353, pid: 1844, process_name: "dnscache (mDNS)", state: "OPEN", notes: "Découverte réseau locale Multicast DNS." }
  ],
  latencies: [
    { target: "1.1.1.1", label: "Cloudflare", latency_ms: 9.2, status: "OK" },
    { target: "9.9.9.9", label: "Quad9", latency_ms: 13.4, status: "OK" },
    { target: "8.8.8.8", label: "Google", latency_ms: 10.8, status: "OK" }
  ]
};

function addSimAudit(module, action, target, detail) {
  const ts = new Date().toISOString().replace("T", " ").slice(0, 19) + "Z";
  sim.audit.unshift({ timestamp: ts, module, action, target, detail, status: "OK" });
}

export const api = {
  async systemInfo() {
    if (isTauri()) return tauriInvoke("system_info");
    return { is_admin: sim.isAdmin, os_mode: "linux-simulation", version: "0.3.0" };
  },

  async relaunchAsAdmin() {
    if (isTauri()) return tauriInvoke("system_relaunch_admin");
    sim.isAdmin = true;
    addSimAudit("system", "UAC_ELEVATE", "werk", "Élévation UAC simulée");
    return "Mode Administrateur simulé activé.";
  },

  async drivrScan() {
    if (isTauri()) return tauriInvoke("drivr_scan");
    const list = sim.usbConnected ? [...sim.drivers, sim.usbDevice] : [...sim.drivers];
    return {
      mode: "linux-simulation",
      total: list.length,
      ok_count: list.filter(d => d.status === "OK").length,
      update_count: list.filter(d => d.status === "UPDATE").length,
      old_count: list.filter(d => d.status === "OLD").length,
      error_count: list.filter(d => d.status === "ERROR").length,
      usb_simulated: sim.usbConnected,
      devices: list
    };
  },

  async drivrSimulateUsb() {
    if (isTauri()) return tauriInvoke("drivr_simulate_usb");
    sim.usbConnected = !sim.usbConnected;
    const event = sim.usbConnected ? "device-connected" : "device-disconnected";
    addSimAudit("drivr", sim.usbConnected ? "HOTPLUG_IN" : "HOTPLUG_OUT", sim.usbDevice.name, sim.usbDevice.hardware_id);
    emitLocal(event, sim.usbDevice);
    return { event, device: sim.usbDevice };
  },

  async drivrUpdate(deviceId, infName, hardwareId, targetVersion, backupDir) {
    if (isTauri()) return tauriInvoke("drivr_update_driver", { deviceId, infName, hardwareId, targetVersion, backupDir });
    const list = sim.usbConnected ? [...sim.drivers, sim.usbDevice] : sim.drivers;
    const target = list.find(d => d.id === deviceId);
    const bpath = `${backupDir || "C:\\WerkBackups\\drivers"}\\${infName || deviceId + ".inf"}`;
    if (target) {
      target._prevVersion = target.version;
      target._prevStatus = target.status;
      target.version = target.available_version || targetVersion;
      target.available_version = null;
      target.status = "OK";
      target.problem_code = null;
      target.age_years = 0.0;
      target.date = "2026-12-24";
      target.signer = "Microsoft WHQL";
      target.backup_path = bpath;
      target.notes = "Pilote mis à jour après sauvegarde .inf (simulation).";
    }
    addSimAudit("drivr", "UPDATE", deviceId, `Backup=${bpath} → ${targetVersion}`);
    return {
      device_id: deviceId,
      backup_path: bpath,
      new_version: targetVersion,
      reboot_recommended: true,
      message: `Sauvegarde .inf effectuée (${infName || deviceId + ".inf"}) puis pilote mis à jour.`
    };
  },

  async drivrRollback(deviceId, infName, backupDir) {
    if (isTauri()) return tauriInvoke("drivr_rollback", { deviceId, infName, backupDir });
    const list = sim.usbConnected ? [...sim.drivers, sim.usbDevice] : sim.drivers;
    const target = list.find(d => d.id === deviceId);
    if (target && target._prevVersion) {
      target.available_version = target.version;
      target.version = target._prevVersion;
      target.status = target._prevStatus || "UPDATE";
      target.backup_path = null;
      target.notes = "Restauré depuis backup .inf.";
    }
    addSimAudit("drivr", "ROLLBACK", deviceId, "Version précédente restaurée depuis .inf");
    return `Pilote ${deviceId} restauré depuis la sauvegarde .inf (simulation).`;
  },

  async drivrReboot() {
    if (isTauri()) return tauriInvoke("drivr_reboot_system");
    addSimAudit("drivr", "REBOOT", "simulation", "Redémarrage simulé");
    return "Redémarrage simulé (aucun redémarrage réel en mode Linux).";
  },

  async appsList() {
    if (isTauri()) return tauriInvoke("apps_list");
    return {
      mode: "linux-simulation",
      total: sim.apps.length,
      updates_count: sim.apps.filter(a => a.status === "UPDATE").length,
      apps: [...sim.apps]
    };
  },

  async appsUpgrade(appId) {
    if (isTauri()) return tauriInvoke("apps_upgrade", { appId });
    const a = sim.apps.find(x => x.id === appId);
    if (a && a.available_version) { a.version = a.available_version; a.available_version = null; a.status = "OK"; }
    addSimAudit("apps", "UPGRADE", appId, "Mise à jour simulée");
    return `${appId} mis à jour (simulation).`;
  },

  async appsUpgradeAll() {
    if (isTauri()) return tauriInvoke("apps_upgrade_all");
    sim.apps.forEach(a => { if (a.available_version) { a.version = a.available_version; a.available_version = null; a.status = "OK"; } });
    addSimAudit("apps", "UPGRADE_ALL", "winget", "Mises à jour globales");
    return "Toutes les mises à jour winget appliquées (simulation).";
  },

  async appsUninstall(appId) {
    if (isTauri()) return tauriInvoke("apps_uninstall", { appId });
    sim.apps = sim.apps.filter(x => x.id !== appId);
    addSimAudit("apps", "UNINSTALL", appId, "Désinstallation simulée");
    return `${appId} désinstallé (simulation).`;
  },

  async cleanerScan(devDirs = []) {
    if (isTauri()) return tauriInvoke("cleaner_scan", { devDirs });
    const total_bytes = sim.cleanTargets.reduce((s, t) => s + t.size_bytes, 0);
    return {
      mode: "linux-simulation",
      total_bytes,
      total_gb: Math.round((total_bytes / 1073741824) * 100) / 100,
      total_files: sim.cleanTargets.reduce((s, t) => s + t.file_count, 0),
      targets: sim.cleanTargets.map(t => (t.id === "dev-caches" && devDirs.length ? { ...t, path: devDirs.join("; ") } : { ...t }))
    };
  },

  async cleanerExecute(targetIds, devDirs = []) {
    if (isTauri()) return tauriInvoke("cleaner_execute", { targetIds, devDirs });
    let freed = 0;
    sim.cleanTargets.forEach(t => {
      if (targetIds.includes(t.id)) {
        freed += t.size_bytes;
        t.size_bytes = 0; t.size_gb = 0; t.file_count = 0;
      }
    });
    const freed_gb = Math.round((freed / 1073741824) * 100) / 100;
    const msg = `${freed_gb.toFixed(2)} Go libérés sur ${targetIds.length} catégorie(s).`;
    addSimAudit("cleaner", "CLEAN", targetIds.join(","), msg);
    return { freed_bytes: freed, freed_gb, cleaned_count: targetIds.length, message: msg };
  },

  async startupList() {
    if (isTauri()) return tauriInvoke("startup_list");
    return {
      mode: "linux-simulation",
      total: sim.startup.length,
      enabled_count: sim.startup.filter(e => e.enabled).length,
      high_impact_count: sim.startup.filter(e => e.impact === "Élevé").length,
      entries: [...sim.startup]
    };
  },

  async startupToggle(entryId, enable) {
    if (isTauri()) return tauriInvoke("startup_toggle", { entryId, enable });
    const e = sim.startup.find(x => x.id === entryId);
    if (e) e.enabled = enable;
    addSimAudit("startup", "TOGGLE", entryId, enable ? "activé" : "désactivé");
    return `${entryId} ${enable ? "activé" : "désactivé"} (simulation).`;
  },

  async networkStatus() {
    if (isTauri()) return tauriInvoke("network_status");
    const servers = sim.dnsProfile === "cloudflare" ? ["1.1.1.1", "1.0.0.1"]
      : sim.dnsProfile === "quad9" ? ["9.9.9.9", "149.112.112.112"] : ["Auto (DHCP)"];
    return {
      mode: "linux-simulation",
      active_dns_profile: sim.dnsProfile,
      dns_servers: servers,
      adapter_name: "Intel Ethernet Controller I226-V (2.5 Gbps)",
      open_ports_count: sim.ports.length,
      ports: [...sim.ports],
      latencies: [...sim.latencies]
    };
  },

  async networkSwitchDns(profile) {
    if (isTauri()) return tauriInvoke("network_switch_dns", { profile });
    sim.dnsProfile = profile;
    addSimAudit("network", "DNS_SWITCH", profile, `DNS=${profile}`);
    return `DNS basculé sur ${profile}.`;
  },

  async networkKillPid(pid) {
    if (isTauri()) return tauriInvoke("network_kill_pid", { pid });
    if (pid <= 4) throw "Refus de terminer un processus noyau critique (PID <= 4).";
    sim.ports = sim.ports.filter(p => p.pid !== pid);
    addSimAudit("network", "KILL_PID", String(pid), "Processus terminé (simulation)");
    return `Processus PID ${pid} terminé (simulation).`;
  },

  async networkLatency() {
    if (isTauri()) return tauriInvoke("network_latency");
    sim.latencies = sim.latencies.map(l => ({
      ...l,
      latency_ms: Math.round((l.latency_ms + (Math.random() * 1.4 - 0.7)) * 10) / 10
    }));
    return [...sim.latencies];
  },

  async auditList() {
    if (isTauri()) return tauriInvoke("audit_list");
    return sim.audit.map((e, i) => ({ ...e, id: `audit-${i}-${e.timestamp}` }));
  },

  async auditClear() {
    if (isTauri()) return tauriInvoke("audit_clear");
    sim.audit = [];
    return "Journal d'opérations effacé.";
  },

  async diagnosticExport() {
    if (isTauri()) return tauriInvoke("diagnostic_export");
    return `# Werk v0.3.0 — Rapport Diagnostic Système\nMode: linux-simulation\nPilotes: ${sim.drivers.length}\nApps: ${sim.apps.length}\nPorts ouverts: ${sim.ports.length}\nEntrées journal: ${sim.audit.length}`;
  },

  async geminiAnalyze(request) {
    if (isTauri()) return tauriInvoke("gemini_analyze", { request });
    const lower = `${request.item_name} ${request.technical_context}`.toLowerCase();
    if (lower.includes("code 28") || lower.includes("error")) {
      return {
        role: `${request.item_name} est un contrôleur matériel sans pilote opérationnel (Code 28).`,
        recommendation: "Installer le pilote officiel constructeur. Werk créera un backup .inf automatiquement.",
        risk_level: "Élevé",
        source: request.api_key ? `Gemini (${request.model})` : "Analyse locale (ajoutez une clé API Gemini dans Paramètres)"
      };
    }
    if (lower.includes("nahimic") || lower.includes("telemetry") || lower.includes("onedrive") || lower.includes("discord")) {
      return {
        role: `${request.item_name} est un composant tiers non essentiel au démarrage de Windows.`,
        recommendation: "Peut être désactivé sans risque pour réduire le temps de démarrage et la mémoire utilisée.",
        risk_level: "Faible",
        source: request.api_key ? `Gemini (${request.model})` : "Analyse locale (ajoutez une clé API Gemini dans Paramètres)"
      };
    }
    if (lower.includes("3389") || lower.includes("445")) {
      return {
        role: `${request.item_name} écoute sur 0.0.0.0 (toutes les interfaces réseau).`,
        recommendation: "Vérifiez que le profil pare-feu bloque les connexions entrantes sur les réseaux publics.",
        risk_level: "Moyen",
        source: request.api_key ? `Gemini (${request.model})` : "Analyse locale (ajoutez une clé API Gemini dans Paramètres)"
      };
    }
    return {
      role: `${request.item_name} est un composant nominal du module ${request.module}.`,
      recommendation: "Aucune anomalie critique. Conservez les mises à jour de sécurité à jour.",
      risk_level: "Faible",
      source: request.api_key ? `Gemini (${request.model})` : "Analyse locale (ajoutez une clé API Gemini dans Paramètres)"
    };
  }
};
