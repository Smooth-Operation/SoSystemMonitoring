use serde::Serialize;
use std::sync::Mutex;
use sysinfo::{Disks, Networks, ProcessesToUpdate, System};

#[derive(Serialize, Clone)]
pub struct CpuInfo {
    brand: String,
    core_count: usize,
    overall_usage: f32,
    per_core_usage: Vec<f32>,
}

#[derive(Serialize, Clone)]
pub struct MemoryInfo {
    total: u64,
    used: u64,
    swap_total: u64,
    swap_used: u64,
}

#[derive(Serialize, Clone)]
pub struct DiskInfo {
    name: String,
    mount: String,
    total: u64,
    used: u64,
    fs: String,
}

#[derive(Serialize, Clone)]
pub struct NetworkInfo {
    name: String,
    received: u64,
    transmitted: u64,
}

#[derive(Serialize, Clone)]
pub struct ProcessInfo {
    pid: u32,
    name: String,
    cpu_usage: f32,
    memory: u64,
}

#[derive(Serialize, Clone)]
pub struct HostInfo {
    hostname: String,
    os: String,
    kernel: String,
    uptime: u64,
}

#[derive(Serialize, Clone)]
pub struct SystemSnapshot {
    cpu: CpuInfo,
    memory: MemoryInfo,
    disks: Vec<DiskInfo>,
    networks: Vec<NetworkInfo>,
    processes: Vec<ProcessInfo>,
    host: HostInfo,
}

pub struct AppState {
    sys: Mutex<System>,
    networks: Mutex<Networks>,
    disks: Mutex<Disks>,
}

#[tauri::command]
fn get_system_info(state: tauri::State<'_, AppState>) -> SystemSnapshot {
    let mut sys = state.sys.lock().unwrap();
    let mut networks = state.networks.lock().unwrap();
    let mut disks = state.disks.lock().unwrap();

    sys.refresh_memory();
    sys.refresh_cpu_all();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    networks.refresh(true);
    disks.refresh(true);

    let cpus = sys.cpus();
    let overall_usage = sys.global_cpu_usage();
    let per_core_usage: Vec<f32> = cpus.iter().map(|c| c.cpu_usage()).collect();
    let brand = cpus.first().map(|c| c.brand().to_string()).unwrap_or_default();

    let cpu = CpuInfo {
        brand,
        core_count: cpus.len(),
        overall_usage,
        per_core_usage,
    };

    let memory = MemoryInfo {
        total: sys.total_memory(),
        used: sys.used_memory(),
        swap_total: sys.total_swap(),
        swap_used: sys.used_swap(),
    };

    let disk_list: Vec<DiskInfo> = disks
        .list()
        .iter()
        .map(|d| DiskInfo {
            name: d.name().to_string_lossy().to_string(),
            mount: d.mount_point().to_string_lossy().to_string(),
            total: d.total_space(),
            used: d.total_space() - d.available_space(),
            fs: d.file_system().to_string_lossy().to_string(),
        })
        .collect();

    let net_list: Vec<NetworkInfo> = networks
        .list()
        .iter()
        .map(|(name, data)| NetworkInfo {
            name: name.clone(),
            received: data.received(),
            transmitted: data.transmitted(),
        })
        .collect();

    let mut procs: Vec<ProcessInfo> = sys
        .processes()
        .values()
        .map(|p| ProcessInfo {
            pid: p.pid().as_u32(),
            name: p.name().to_string_lossy().to_string(),
            cpu_usage: p.cpu_usage(),
            memory: p.memory(),
        })
        .collect();
    procs.sort_by(|a, b| b.cpu_usage.partial_cmp(&a.cpu_usage).unwrap_or(std::cmp::Ordering::Equal));
    procs.truncate(10);

    let host = HostInfo {
        hostname: System::host_name().unwrap_or_default(),
        os: System::long_os_version().unwrap_or_default(),
        kernel: System::kernel_version().unwrap_or_default(),
        uptime: System::uptime(),
    };

    SystemSnapshot {
        cpu,
        memory,
        disks: disk_list,
        networks: net_list,
        processes: procs,
        host,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut sys = System::new_all();
    sys.refresh_all();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            sys: Mutex::new(sys),
            networks: Mutex::new(Networks::new_with_refreshed_list()),
            disks: Mutex::new(Disks::new_with_refreshed_list()),
        })
        .invoke_handler(tauri::generate_handler![get_system_info])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
