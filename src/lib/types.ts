export interface CpuInfo {
  brand: string;
  core_count: number;
  overall_usage: number;
  per_core_usage: number[];
}

export interface MemoryInfo {
  total: number;
  used: number;
  swap_total: number;
  swap_used: number;
}

export interface DiskInfo {
  name: string;
  mount: string;
  total: number;
  used: number;
  fs: string;
}

export interface NetworkInfo {
  name: string;
  received: number;
  transmitted: number;
}

export interface ProcessInfo {
  pid: number;
  name: string;
  cpu_usage: number;
  memory: number;
}

export interface HostInfo {
  hostname: string;
  os: string;
  kernel: string;
  uptime: number;
}

export interface SystemSnapshot {
  cpu: CpuInfo;
  memory: MemoryInfo;
  disks: DiskInfo[];
  networks: NetworkInfo[];
  processes: ProcessInfo[];
  host: HostInfo;
}
