use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RedisInfo {
    server: ServerInfo,
    clients: ClientsInfo,
    memory: MemoryInfo,
    persistence: PersistenceInfo,
    stats: StatsInfo,
    replication: ReplicationInfo,
    cpu: CpuInfo,
    cluster: ClusterInfo,
    keyspace: HashMap<String, KeyspaceInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct ServerInfo {
    redis_version: String,
    redis_git_sha1: String,
    redis_git_dirty: i32,
    redis_build_id: String,
    redis_mode: String,
    os: String,
    arch_bits: i32,
    multiplexing_api: String,
    atomicvar_api: String,
    gcc_version: String,
    process_id: i32,
    run_id: String,
    tcp_port: i32,
    uptime_in_seconds: i64,
    uptime_in_days: i32,
    hz: i32,
    configured_hz: i32,
    lru_clock: i32,
    executable: String,
    config_file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct ClientsInfo {
    connected_clients: i32,
    client_recent_max_input_buffer: i32,
    client_recent_max_output_buffer: i32,
    blocked_clients: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct MemoryInfo {
    used_memory: i64,
    used_memory_human: String,
    used_memory_rss: i64,
    used_memory_rss_human: String,
    used_memory_peak: i64,
    used_memory_peak_human: String,
    used_memory_peak_perc: String,
    used_memory_overhead: i64,
    used_memory_startup: i64,
    used_memory_dataset: i64,
    used_memory_dataset_perc: String,
    allocator_allocated: i64,
    allocator_active: i64,
    allocator_resident: i64,
    total_system_memory: i64,
    total_system_memory_human: String,
    used_memory_lua: i64,
    used_memory_lua_human: String,
    used_memory_scripts: i64,
    used_memory_scripts_human: String,
    number_of_cached_scripts: i32,
    maxmemory: i64,
    maxmemory_human: String,
    maxmemory_policy: String,
    allocator_frag_ratio: f32,
    allocator_frag_bytes: i64,
    allocator_rss_ratio: f32,
    allocator_rss_bytes: i64,
    rss_overhead_ratio: f32,
    rss_overhead_bytes: i64,
    mem_fragmentation_ratio: f32,
    mem_fragmentation_bytes: i64,
    mem_not_counted_for_evict: i64,
    mem_replication_backlog: i64,
    mem_clients_slaves: i64,
    mem_clients_normal: i64,
    mem_aof_buffer: i64,
    mem_allocator: String,
    active_defrag_running: i32,
    lazyfree_pending_objects: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct PersistenceInfo {
    loading: i32,
    rdb_changes_since_last_save: i64,
    rdb_bgsave_in_progress: i32,
    rdb_last_save_time: i64,
    rdb_last_bgsave_status: String,
    rdb_last_bgsave_time_sec: i64,
    rdb_current_bgsave_time_sec: i64,
    rdb_last_cow_size: i64,
    aof_enabled: i32,
    aof_rewrite_in_progress: i32,
    aof_rewrite_scheduled: i32,
    aof_last_rewrite_time_sec: i64,
    aof_current_rewrite_time_sec: i64,
    aof_last_bgrewrite_status: String,
    aof_last_write_status: String,
    aof_last_cow_size: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct StatsInfo {
    total_connections_received: i64,
    total_commands_processed: i64,
    instantaneous_ops_per_sec: i32,
    total_net_input_bytes: i64,
    total_net_output_bytes: i64,
    instantaneous_input_kbps: f32,
    instantaneous_output_kbps: f32,
    rejected_connections: i32,
    sync_full: i32,
    sync_partial_ok: i32,
    sync_partial_err: i32,
    expired_keys: i64,
    expired_stale_perc: f32,
    expired_time_cap_reached_count: i64,
    evicted_keys: i64,
    keyspace_hits: i64,
    keyspace_misses: i64,
    pubsub_channels: i32,
    pubsub_patterns: i32,
    latest_fork_usec: i64,
    migrate_cached_sockets: i64,
    slave_expires_tracked_keys: i64,
    active_defrag_hits: i64,
    active_defrag_misses: i64,
    active_defrag_key_hits: i64,
    active_defrag_key_misses: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct ReplicationInfo {
    role: String,
    connected_slaves: i32,
    master_replid: String,
    master_replid2: String,
    master_repl_offset: i64,
    second_repl_offset: i64,
    repl_backlog_active: i32,
    repl_backlog_size: i64,
    repl_backlog_first_byte_offset: i64,
    repl_backlog_histlen: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct CpuInfo {
    used_cpu_sys: f64,
    used_cpu_user: f64,
    used_cpu_sys_children: f64,
    used_cpu_user_children: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct ClusterInfo {
    cluster_enabled: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct KeyspaceInfo {
    keys: i64,
    expires: i64,
    avg_ttl: i64,
}

impl RedisInfo {
    pub fn parse_info(info: &str) -> Self {
        let mut redis_info = RedisInfo::default();
        let mut current_section = "";

        for line in info.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                // 更新 section
                if line.starts_with('#') {
                    current_section = line[1..].trim();
                }
                continue;
            }

            if let Some((key, value)) = line.split_once(':') {
                match current_section {
                    "Server" => match key {
                        "redis_version" => redis_info.server.redis_version = value.to_string(),
                        "redis_git_sha1" => redis_info.server.redis_git_sha1 = value.to_string(),
                        "redis_git_dirty" => {
                            redis_info.server.redis_git_dirty = value.parse().unwrap_or(0)
                        }
                        "redis_build_id" => redis_info.server.redis_build_id = value.to_string(),
                        "redis_mode" => redis_info.server.redis_mode = value.to_string(),
                        "os" => redis_info.server.os = value.to_string(),
                        "arch_bits" => redis_info.server.arch_bits = value.parse().unwrap_or(0),
                        "multiplexing_api" => {
                            redis_info.server.multiplexing_api = value.to_string()
                        }
                        "atomicvar_api" => redis_info.server.atomicvar_api = value.to_string(),
                        "gcc_version" => redis_info.server.gcc_version = value.to_string(),
                        "process_id" => redis_info.server.process_id = value.parse().unwrap_or(0),
                        "run_id" => redis_info.server.run_id = value.to_string(),
                        "tcp_port" => redis_info.server.tcp_port = value.parse().unwrap_or(0),
                        "uptime_in_seconds" => {
                            redis_info.server.uptime_in_seconds = value.parse().unwrap_or(0)
                        }
                        "uptime_in_days" => {
                            redis_info.server.uptime_in_days = value.parse().unwrap_or(0)
                        }
                        "hz" => redis_info.server.hz = value.parse().unwrap_or(0),
                        "configured_hz" => {
                            redis_info.server.configured_hz = value.parse().unwrap_or(0)
                        }
                        "lru_clock" => redis_info.server.lru_clock = value.parse().unwrap_or(0),
                        "executable" => redis_info.server.executable = value.to_string(),
                        "config_file" => redis_info.server.config_file = value.to_string(),
                        _ => {}
                    },
                    "Clients" => match key {
                        "connected_clients" => {
                            redis_info.clients.connected_clients = value.parse().unwrap_or(0)
                        }
                        "client_recent_max_input_buffer" => {
                            redis_info.clients.client_recent_max_input_buffer =
                                value.parse().unwrap_or(0)
                        }
                        "client_recent_max_output_buffer" => {
                            redis_info.clients.client_recent_max_output_buffer =
                                value.parse().unwrap_or(0)
                        }
                        "blocked_clients" => {
                            redis_info.clients.blocked_clients = value.parse().unwrap_or(0)
                        }
                        _ => {}
                    },
                    "Memory" => match key {
                        "used_memory" => redis_info.memory.used_memory = value.parse().unwrap_or(0),
                        "used_memory_human" => {
                            redis_info.memory.used_memory_human = String::from(value)
                        }
                        "used_memory_rss" => {
                            redis_info.memory.used_memory_rss = value.parse().unwrap_or(0)
                        }
                        "used_memory_rss_human" => {
                            redis_info.memory.used_memory_rss_human = String::from(value)
                        }
                        "used_memory_peak" => {
                            redis_info.memory.used_memory_peak = value.parse().unwrap_or(0)
                        }
                        "used_memory_peak_human" => {
                            redis_info.memory.used_memory_peak_human = String::from(value)
                        }
                        "used_memory_peak_perc" => {
                            redis_info.memory.used_memory_peak_perc = String::from(value)
                        }
                        "used_memory_overhead" => {
                            redis_info.memory.used_memory_overhead = value.parse().unwrap_or(0)
                        }
                        "used_memory_startup" => {
                            redis_info.memory.used_memory_startup = value.parse().unwrap_or(0)
                        }
                        "used_memory_dataset" => {
                            redis_info.memory.used_memory_dataset = value.parse().unwrap_or(0)
                        }
                        "used_memory_dataset_perc" => {
                            redis_info.memory.used_memory_dataset_perc = String::from(value)
                        }
                        "allocator_allocated" => {
                            redis_info.memory.allocator_allocated = value.parse().unwrap_or(0)
                        }
                        "allocator_active" => {
                            redis_info.memory.allocator_active = value.parse().unwrap_or(0)
                        }
                        "allocator_resident" => {
                            redis_info.memory.allocator_resident = value.parse().unwrap_or(0)
                        }
                        "total_system_memory" => {
                            redis_info.memory.total_system_memory = value.parse().unwrap_or(0)
                        }
                        "total_system_memory_human" => {
                            redis_info.memory.total_system_memory_human = String::from(value)
                        }
                        "used_memory_lua" => {
                            redis_info.memory.used_memory_lua = value.parse().unwrap_or(0)
                        }
                        "used_memory_lua_human" => {
                            redis_info.memory.used_memory_lua_human = String::from(value)
                        }
                        "used_memory_scripts" => {
                            redis_info.memory.used_memory_scripts = value.parse().unwrap_or(0)
                        }
                        "used_memory_scripts_human" => {
                            redis_info.memory.used_memory_scripts_human = String::from(value)
                        }
                        "number_of_cached_scripts" => {
                            redis_info.memory.number_of_cached_scripts = value.parse().unwrap_or(0)
                        }
                        "maxmemory" => redis_info.memory.maxmemory = value.parse().unwrap_or(0),
                        "maxmemory_human" => {
                            redis_info.memory.maxmemory_human = String::from(value)
                        }
                        "maxmemory_policy" => {
                            redis_info.memory.maxmemory_policy = String::from(value)
                        }
                        "allocator_frag_ratio" => {
                            redis_info.memory.allocator_frag_ratio = value.parse().unwrap_or(0.0)
                        }
                        "allocator_frag_bytes" => {
                            redis_info.memory.allocator_frag_bytes = value.parse().unwrap_or(0)
                        }
                        "allocator_rss_ratio" => {
                            redis_info.memory.allocator_rss_ratio = value.parse().unwrap_or(0.0)
                        }
                        "allocator_rss_bytes" => {
                            redis_info.memory.allocator_rss_bytes = value.parse().unwrap_or(0)
                        }
                        "rss_overhead_ratio" => {
                            redis_info.memory.rss_overhead_ratio = value.parse().unwrap_or(0.0)
                        }
                        "rss_overhead_bytes" => {
                            redis_info.memory.rss_overhead_bytes = value.parse().unwrap_or(0)
                        }
                        "mem_fragmentation_ratio" => {
                            redis_info.memory.mem_fragmentation_ratio = value.parse().unwrap_or(0.0)
                        }
                        "mem_fragmentation_bytes" => {
                            redis_info.memory.mem_fragmentation_bytes = value.parse().unwrap_or(0)
                        }
                        "mem_not_counted_for_evict" => {
                            redis_info.memory.mem_not_counted_for_evict = value.parse().unwrap_or(0)
                        }
                        "mem_replication_backlog" => {
                            redis_info.memory.mem_replication_backlog = value.parse().unwrap_or(0)
                        }
                        "mem_clients_slaves" => {
                            redis_info.memory.mem_clients_slaves = value.parse().unwrap_or(0)
                        }
                        "mem_clients_normal" => {
                            redis_info.memory.mem_clients_normal = value.parse().unwrap_or(0)
                        }
                        "mem_aof_buffer" => {
                            redis_info.memory.mem_aof_buffer = value.parse().unwrap_or(0)
                        }
                        "mem_allocator" => redis_info.memory.mem_allocator = String::from(value),
                        "active_defrag_running" => {
                            redis_info.memory.active_defrag_running = value.parse().unwrap_or(0)
                        }
                        "lazyfree_pending_objects" => {
                            redis_info.memory.lazyfree_pending_objects = value.parse().unwrap_or(0)
                        }
                        _ => {}
                    },
                    "Persistence" => match key {
                        "loading" => redis_info.persistence.loading = value.parse().unwrap_or(0),
                        "rdb_changes_since_last_save" => {
                            redis_info.persistence.rdb_changes_since_last_save =
                                value.parse().unwrap_or(0)
                        }
                        "rdb_bgsave_in_progress" => {
                            redis_info.persistence.rdb_bgsave_in_progress =
                                value.parse().unwrap_or(0)
                        }
                        "rdb_last_save_time" => {
                            redis_info.persistence.rdb_last_save_time = value.parse().unwrap_or(0)
                        }
                        "rdb_last_bgsave_status" => {
                            redis_info.persistence.rdb_last_bgsave_status = String::from(value)
                        }
                        "rdb_last_bgsave_time_sec" => {
                            redis_info.persistence.rdb_last_bgsave_time_sec =
                                value.parse().unwrap_or(0)
                        }
                        "rdb_current_bgsave_time_sec" => {
                            redis_info.persistence.rdb_current_bgsave_time_sec =
                                value.parse().unwrap_or(0)
                        }
                        "rdb_last_cow_size" => {
                            redis_info.persistence.rdb_last_cow_size = value.parse().unwrap_or(0)
                        }
                        "aof_enabled" => {
                            redis_info.persistence.aof_enabled = value.parse().unwrap_or(0)
                        }
                        "aof_rewrite_in_progress" => {
                            redis_info.persistence.aof_rewrite_in_progress =
                                value.parse().unwrap_or(0)
                        }
                        "aof_rewrite_scheduled" => {
                            redis_info.persistence.aof_rewrite_scheduled =
                                value.parse().unwrap_or(0)
                        }
                        "aof_last_rewrite_time_sec" => {
                            redis_info.persistence.aof_last_rewrite_time_sec =
                                value.parse().unwrap_or(0)
                        }
                        "aof_current_rewrite_time_sec" => {
                            redis_info.persistence.aof_current_rewrite_time_sec =
                                value.parse().unwrap_or(0)
                        }

                        "aof_last_bgrewrite_status" => {
                            redis_info.persistence.aof_last_bgrewrite_status = String::from(value)
                        }
                        "aof_last_write_status" => {
                            redis_info.persistence.aof_last_write_status = String::from(value)
                        }
                        "aof_last_cow_size" => {
                            redis_info.persistence.aof_last_cow_size = value.parse().unwrap_or(0)
                        }
                        _ => {}
                    },
                    "Stats" => match key {
                        "total_connections_received" => {
                            redis_info.stats.total_connections_received = value.parse().unwrap_or(0)
                        }
                        "total_commands_processed" => {
                            redis_info.stats.total_commands_processed = value.parse().unwrap_or(0)
                        }
                        "instantaneous_ops_per_sec" => {
                            redis_info.stats.instantaneous_ops_per_sec = value.parse().unwrap_or(0)
                        }
                        "total_net_input_bytes" => {
                            redis_info.stats.total_net_input_bytes = value.parse().unwrap_or(0)
                        }
                        "total_net_output_bytes" => {
                            redis_info.stats.total_net_output_bytes = value.parse().unwrap_or(0)
                        }
                        "instantaneous_input_kbps" => {
                            redis_info.stats.instantaneous_input_kbps = value.parse().unwrap_or(0_f32)
                        }
                        "instantaneous_output_kbps" => {
                            redis_info.stats.instantaneous_output_kbps = value.parse().unwrap_or(0_f32)
                        }
                        "rejected_connections" => {
                            redis_info.stats.rejected_connections = value.parse().unwrap_or(0)
                        }
                        "sync_full" => redis_info.stats.sync_full = value.parse().unwrap_or(0),
                        "sync_partial_ok" => {
                            redis_info.stats.sync_partial_ok = value.parse().unwrap_or(0)
                        }
                        "sync_partial_err" => {
                            redis_info.stats.sync_partial_err = value.parse().unwrap_or(0)
                        }
                        "expired_keys" => {
                            redis_info.stats.expired_keys = value.parse().unwrap_or(0)
                        }
                        "expired_stale_perc" => {
                            redis_info.stats.expired_stale_perc = value.parse().unwrap_or(0_f32)
                        }
                        "expired_time_cap_reached_count" => {
                            redis_info.stats.expired_time_cap_reached_count =
                                value.parse().unwrap_or(0)
                        }
                        "evicted_keys" => {
                            redis_info.stats.evicted_keys = value.parse().unwrap_or(0)
                        }
                        "keyspace_hits" => {
                            redis_info.stats.keyspace_hits = value.parse().unwrap_or(0)
                        }
                        "keyspace_misses" => {
                            redis_info.stats.keyspace_misses = value.parse().unwrap_or(0)
                        }
                        "pubsub_channels" => {
                            redis_info.stats.pubsub_channels = value.parse().unwrap_or(0)
                        }
                        "pubsub_patterns" => {
                            redis_info.stats.pubsub_patterns = value.parse().unwrap_or(0)
                        }
                        "latest_fork_usec" => {
                            redis_info.stats.latest_fork_usec = value.parse().unwrap_or(0)
                        }
                        "migrate_cached_sockets" => {
                            redis_info.stats.migrate_cached_sockets = value.parse().unwrap_or(0)
                        }
                        "slave_expires_tracked_keys" => {
                            redis_info.stats.slave_expires_tracked_keys = value.parse().unwrap_or(0)
                        }
                        "active_defrag_hits" => {
                            redis_info.stats.active_defrag_hits = value.parse().unwrap_or(0)
                        }
                        "active_defrag_misses" => {
                            redis_info.stats.active_defrag_misses = value.parse().unwrap_or(0)
                        }
                        "active_defrag_key_hits" => {
                            redis_info.stats.active_defrag_key_hits = value.parse().unwrap_or(0)
                        }
                        "active_defrag_key_misses" => {
                            redis_info.stats.active_defrag_key_misses = value.parse().unwrap_or(0)
                        }
                        _ => {}
                    },
                    "Replication" => match key {
                        "role" => {
                            redis_info.replication.role = value.to_string();
                        }
                        "connected_slaves" => {
                            redis_info.replication.connected_slaves = value.parse().unwrap_or(0)
                        }
                        "master_replid" => {
                            redis_info.replication.master_replid = value.to_string();
                        }
                        "master_replid2" => {
                            redis_info.replication.master_replid2 = value.to_string();
                        }
                        "master_repl_offset" => {
                            redis_info.replication.master_repl_offset = value.parse().unwrap_or(0)
                        }
                        "second_repl_offset" => {
                            redis_info.replication.second_repl_offset = value.parse().unwrap_or(0)
                        }
                        "repl_backlog_active" => {
                            redis_info.replication.repl_backlog_active = value.parse().unwrap_or(0)
                        }
                        "repl_backlog_size" => {
                            redis_info.replication.repl_backlog_size = value.parse().unwrap_or(0)
                        }
                        "repl_backlog_first_byte_offset" => {
                            redis_info.replication.repl_backlog_first_byte_offset =
                                value.parse().unwrap_or(0)
                        }
                        "repl_backlog_histlen" => {
                            redis_info.replication.repl_backlog_histlen = value.parse().unwrap_or(0)
                        }
                        _ => {}
                    },
                    "CPU" => match key {
                        "used_cpu_sys" => {
                            redis_info.cpu.used_cpu_sys = value.parse().unwrap_or(0_f64)
                        }
                        "used_cpu_user" => {
                            redis_info.cpu.used_cpu_user = value.parse().unwrap_or(0_f64)
                        }
                        "used_cpu_sys_children" => {
                            redis_info.cpu.used_cpu_sys_children = value.parse().unwrap_or(0_f64)
                        }
                        "used_cpu_user_children" => {
                            redis_info.cpu.used_cpu_user_children = value.parse().unwrap_or(0_f64)
                        }
                        _ => {}
                    },
                    "Cluster" => match key {
                        "cluster_enabled" => {
                            redis_info.cluster.cluster_enabled = value.parse().unwrap_or(0);
                        }
                        _ => {}
                    },
                    "Keyspace" => {
                        // db0:keys=2,expires=0,avg_ttl=0
                        let mut ks = KeyspaceInfo::default();
                        for part in value.split(',') {
                            if let Some((k, v)) = part.split_once('=') {
                                match k {
                                    "keys" => ks.keys = v.parse().unwrap_or(0),
                                    "expires" => ks.expires = v.parse().unwrap_or(0),
                                    "avg_ttl" => ks.avg_ttl = v.parse().unwrap_or(0),
                                    _ => {}
                                }
                            }
                        }
                        redis_info.keyspace.insert(key.to_string(), ks);
                    }
                    _ => {}
                }
            }
        }

        redis_info
    }
}
