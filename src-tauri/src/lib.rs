pub mod modules;

use modules::{apps, audit, cleaner, drivr, gemini, network, startup};
use tauri::Emitter;

#[tauri::command]
fn system_info() -> modules::SystemInfo {
    modules::get_system_info()
}

#[tauri::command]
fn system_relaunch_admin() -> Result<String, String> {
    modules::relaunch_as_admin()
}

#[tauri::command]
fn drivr_scan() -> Result<drivr::DriverScanReport, String> {
    drivr::scan_devices()
}

#[tauri::command]
fn drivr_simulate_usb(app: tauri::AppHandle) -> Result<drivr::HotplugEventPayload, String> {
    let payload = drivr::toggle_simulated_usb();
    let _ = app.emit(&payload.event, &payload.device);
    Ok(payload)
}

#[tauri::command]
fn drivr_update_driver(
    device_id: String,
    inf_name: String,
    hardware_id: String,
    target_version: String,
    backup_dir: String,
) -> Result<drivr::DriverUpdateResult, String> {
    drivr::backup_and_update_driver(&device_id, &inf_name, &hardware_id, &target_version, &backup_dir)
}

#[tauri::command]
fn drivr_rollback(device_id: String, inf_name: String, backup_dir: String) -> Result<String, String> {
    drivr::rollback_driver(&device_id, &inf_name, &backup_dir)
}

#[tauri::command]
fn drivr_reboot_system() -> Result<String, String> {
    drivr::request_system_reboot()
}

#[tauri::command]
fn apps_list() -> Result<apps::AppsReport, String> {
    apps::list_apps()
}

#[tauri::command]
fn apps_upgrade(app_id: String) -> Result<String, String> {
    apps::upgrade_app(&app_id)
}

#[tauri::command]
fn apps_upgrade_all() -> Result<String, String> {
    apps::upgrade_all_apps()
}

#[tauri::command]
fn apps_uninstall(app_id: String) -> Result<String, String> {
    apps::uninstall_app(&app_id)
}

#[tauri::command]
fn cleaner_scan(dev_dirs: Vec<String>) -> Result<cleaner::CleanScanReport, String> {
    cleaner::scan_clean_targets(dev_dirs)
}

#[tauri::command]
fn cleaner_execute(target_ids: Vec<String>, dev_dirs: Vec<String>) -> Result<cleaner::CleanExecResult, String> {
    cleaner::clean_selected(target_ids, dev_dirs)
}

#[tauri::command]
fn startup_list() -> Result<startup::StartupReport, String> {
    startup::list_startup_entries()
}

#[tauri::command]
fn startup_toggle(entry_id: String, enable: bool) -> Result<String, String> {
    startup::toggle_startup_entry(&entry_id, enable)
}

#[tauri::command]
fn network_status() -> Result<network::NetworkReport, String> {
    network::get_network_status()
}

#[tauri::command]
fn network_switch_dns(profile: String) -> Result<String, String> {
    network::switch_dns(&profile)
}

#[tauri::command]
fn network_kill_pid(pid: u32) -> Result<String, String> {
    network::kill_process_by_pid(pid)
}

#[tauri::command]
fn network_latency() -> Result<Vec<network::LatencySample>, String> {
    network::run_latency_test()
}

#[tauri::command]
fn audit_list() -> Vec<audit::AuditEntry> {
    audit::list_entries(80)
}

#[tauri::command]
fn audit_clear() -> Result<String, String> {
    audit::clear_entries()
}

#[tauri::command]
fn diagnostic_export() -> Result<String, String> {
    audit::export_diagnostic_markdown()
}

#[tauri::command]
async fn gemini_analyze(request: gemini::GeminiRequest) -> Result<gemini::GeminiDiagnosis, String> {
    gemini::analyze_item(request).await
}

#[cfg(target_os = "windows")]
fn spawn_hotplug_watcher(app: tauri::AppHandle) {
    tauri::async_runtime::spawn(async move {
        use std::collections::HashMap;
        let mut prev: HashMap<String, drivr::DriverDevice> = drivr::scan_devices()
            .map(|r| r.devices.into_iter().map(|d| (d.instance_id.clone(), d)).collect())
            .unwrap_or_default();

        loop {
            tokio::time::sleep(std::time::Duration::from_secs(4)).await;
            if let Ok(rep) = drivr::scan_devices() {
                let curr: HashMap<String, drivr::DriverDevice> = rep
                    .devices
                    .into_iter()
                    .map(|d| (d.instance_id.clone(), d))
                    .collect();

                for (id, dev) in &curr {
                    if !prev.contains_key(id) {
                        let _ = app.emit("device-connected", dev);
                    }
                }
                for (id, dev) in &prev {
                    if !curr.contains_key(id) {
                        let _ = app.emit("device-disconnected", dev);
                    }
                }
                prev = curr;
            }
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|_app| {
            #[cfg(target_os = "windows")]
            spawn_hotplug_watcher(_app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            system_info,
            system_relaunch_admin,
            drivr_scan,
            drivr_simulate_usb,
            drivr_update_driver,
            drivr_rollback,
            drivr_reboot_system,
            apps_list,
            apps_upgrade,
            apps_upgrade_all,
            apps_uninstall,
            cleaner_scan,
            cleaner_execute,
            startup_list,
            startup_toggle,
            network_status,
            network_switch_dns,
            network_kill_pid,
            network_latency,
            audit_list,
            audit_clear,
            diagnostic_export,
            gemini_analyze,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Werk Tauri application");
}
