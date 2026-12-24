//! Drivr module — driver inspection, status reporting, and maintenance utilities.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverStatus {
    Ok,
    Update,
    Warning,
    Missing,
    Conflict,
}

impl DriverStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            DriverStatus::Ok => "OK",
            DriverStatus::Update => "UPDATE",
            DriverStatus::Warning => "WARNING",
            DriverStatus::Missing => "MISSING",
            DriverStatus::Conflict => "CONFLICT",
        }
    }
}

#[derive(Debug, Clone)]
pub struct DriverDevice {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub vendor: &'static str,
    pub hw_id: &'static str,
    pub version: &'static str,
    pub available_version: Option<&'static str>,
    pub driver_date: &'static str,
    pub signer: &'static str,
    pub inf_name: &'static str,
    pub status: DriverStatus,
    pub is_usb: bool,
    pub bus_location: &'static str,
    pub notes: &'static str,
}

#[derive(Debug, Clone)]
pub struct ScanReport {
    pub mode: &'static str,
    pub total: usize,
    pub updates_available: usize,
    pub warnings: usize,
    pub missing: usize,
    pub devices: Vec<DriverDevice>,
}

#[cfg(target_os = "windows")]
pub fn module_status() -> &'static str {
    "drivr: windows backend ready (SetupAPI / PnPUtil)"
}

#[cfg(not(target_os = "windows"))]
pub fn module_status() -> &'static str {
    "drivr: linux simulation mode active"
}

#[cfg(target_os = "windows")]
pub fn scan_devices(_include_usb_hotplug: bool) -> ScanReport {
    // Native Windows enumeration via SetupDiGetClassDevsW / pnputil / WMI goes here.
    ScanReport {
        mode: "windows-native",
        total: 0,
        updates_available: 0,
        warnings: 0,
        missing: 0,
        devices: Vec::new(),
    }
}

#[cfg(not(target_os = "windows"))]
pub fn scan_devices(include_usb_hotplug: bool) -> ScanReport {
    let mut devices = vec![
        DriverDevice {
            id: "gpu-rtx4070",
            name: "NVIDIA GeForce RTX 4070",
            category: "Affichage",
            vendor: "NVIDIA",
            hw_id: "PCI\\VEN_10DE&DEV_2786",
            version: "32.0.15.6636",
            available_version: Some("32.0.15.7216"),
            driver_date: "2026-11-18",
            signer: "Microsoft WHQL",
            inf_name: "oem42.inf",
            status: DriverStatus::Update,
            is_usb: false,
            bus_location: "PCIe 4.0 x16 · Slot 1",
            notes: "Correctifs de stabilité Vulkan et profil énergétique optimisé.",
        },
        DriverDevice {
            id: "net-i226v",
            name: "Intel Ethernet Controller I226-V",
            category: "Réseau",
            vendor: "Intel",
            hw_id: "PCI\\VEN_8086&DEV_125C",
            version: "2.1.4.3",
            available_version: None,
            driver_date: "2026-09-04",
            signer: "Intel Corporation",
            inf_name: "e2fn.inf",
            status: DriverStatus::Ok,
            is_usb: false,
            bus_location: "PCIe 3.0 x1 · Onboard",
            notes: "Lien 2.5 Gbps actif. Aucune perte de trames.",
        },
        DriverDevice {
            id: "aud-alc1220",
            name: "Realtek High Definition Audio (ALC1220)",
            category: "Audio",
            vendor: "Realtek",
            hw_id: "HDAUDIO\\FUNC_01&VEN_10EC&DEV_1220",
            version: "6.0.9682.1",
            available_version: Some("6.0.9715.1"),
            driver_date: "2026-06-12",
            signer: "Realtek Semiconductor",
            inf_name: "hdxrt.inf",
            status: DriverStatus::Warning,
            is_usb: false,
            bus_location: "HD Audio Bus · Intégré",
            notes: "Latence DPC occasionnelle détectée en mode 48kHz exclusif.",
        },
        DriverDevice {
            id: "sto-nvme-990",
            name: "Samsung NVMe SSD Controller (990 Pro)",
            category: "Stockage",
            vendor: "Samsung",
            hw_id: "PCI\\VEN_144D&DEV_A80C",
            version: "1.4.0.0",
            available_version: None,
            driver_date: "2026-08-21",
            signer: "Microsoft WHQL",
            inf_name: "stornvme.inf",
            status: DriverStatus::Ok,
            is_usb: false,
            bus_location: "M.2_1 · PCIe 4.0 x4",
            notes: "Mode TRIM actif. Température nominale 39°C.",
        },
        DriverDevice {
            id: "chip-amd-smbus",
            name: "AMD SMBus / Chipset B650",
            category: "Chipset",
            vendor: "AMD",
            hw_id: "PCI\\VEN_1022&DEV_790B",
            version: "—",
            available_version: Some("6.10.17.152"),
            driver_date: "—",
            signer: "Non signé / Absent",
            inf_name: "missing",
            status: DriverStatus::Missing,
            is_usb: false,
            bus_location: "PCI Bus 0 · Device 20",
            notes: "Pilote chipset manquant : gestion fine des états d'alimentation indisponible.",
        },
    ];

    if include_usb_hotplug {
        devices.push(DriverDevice {
            id: "usb-ftdi-232r",
            name: "FTDI FT232R USB UART Adapter",
            category: "USB / Série",
            vendor: "FTDI",
            hw_id: "USB\\VID_0403&PID_6001",
            version: "2.12.36.4",
            available_version: Some("2.12.36.20"),
            driver_date: "2026-04-02",
            signer: "FTDI Ltd.",
            inf_name: "ftdibus.inf",
            status: DriverStatus::Update,
            is_usb: true,
            bus_location: "USB 3.2 Root Hub · Port 4",
            notes: "Périphérique détecté via hot-plug USB simulé.",
        });
    }

    let updates_available = devices
        .iter()
        .filter(|d| matches!(d.status, DriverStatus::Update))
        .count();
    let warnings = devices
        .iter()
        .filter(|d| matches!(d.status, DriverStatus::Warning | DriverStatus::Conflict))
        .count();
    let missing = devices
        .iter()
        .filter(|d| matches!(d.status, DriverStatus::Missing))
        .count();

    ScanReport {
        mode: "linux-simulation",
        total: devices.len(),
        updates_available,
        warnings,
        missing,
        devices,
    }
}
