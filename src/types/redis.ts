// Redis 相关类型定义

// Redis 键类型
export type RedisKeyType = 'string' | 'list' | 'set' | 'zset' | 'hash' | 'stream' | 'module';

// Redis 键信息
export interface RedisKeyInfo {
  key: string;
  type: RedisKeyType;
  ttl: number; // -1: 永不过期, -2: 已过期, >0: 剩余秒数
  size: number; // 键占用的内存大小（字节）
  encoding?: string; // 内部编码方式
  idletime?: number; // 空闲时间（秒）
}

// Redis 键值数据
export interface RedisKeyData {
  key: string;
  value: any;
  type: RedisKeyType;
  ttl: number;
  size: number;
  connectionId: number;
  database: number;
}

// Redis 服务器信息
export interface RedisServerInfo {
  version: string;
  mode: 'standalone' | 'cluster' | 'sentinel';
  os: string;
  arch_bits: number;
  process_id: number;
  tcp_port: number;
  uptime_in_seconds: number;
  memory: {
    used_memory: number;
    used_memory_human: string;
    used_memory_peak: number;
    used_memory_peak_human: string;
    total_system_memory: number;
    total_system_memory_human: string;
  };
  clients: {
    connected_clients: number;
    client_recent_max_input_buffer: number;
    client_recent_max_output_buffer: number;
  };
  stats: {
    total_commands_processed: number;
    total_connections_received: number;
    instantaneous_ops_per_sec: number;
    total_net_input_bytes: number;
    total_net_output_bytes: number;
    keyspace_hits: number;
    keyspace_misses: number;
  };
  persistence: {
    loading: boolean;
    rdb_changes_since_last_save: number;
    rdb_bgsave_in_progress: boolean;
    rdb_last_save_time: number;
    rdb_last_bgsave_status: string;
    aof_enabled: boolean;
    aof_rewrite_in_progress: boolean;
    aof_last_rewrite_time_sec: number;
  };
  replication: {
    role: 'master' | 'slave';
    connected_slaves: number;
    master_replid: string;
    master_repl_offset: number;
  };
}

// Redis 数据库信息
export interface RedisDatabaseInfo {
  index: number;
  keys: number;
  expires: number;
  avg_ttl: number;
}

// Redis 树节点
export interface RedisTreeNode {
  key: string;
  label: string;
  type: 'folder' | 'key';
  keyType?: RedisKeyType;
  children?: RedisTreeNode[];
  isLeaf: boolean;
  ttl?: number;
  size?: number;
}

// Redis 命令执行结果
export interface RedisCommandResult {
  command: string;
  result: any;
  execution_time: number;
  error?: string;
}

// Redis 集群节点信息
export interface RedisClusterNode {
  id: string;
  ip: string;
  port: number;
  flags: string[];
  master_id?: string;
  ping_sent: number;
  pong_recv: number;
  config_epoch: number;
  link_state: 'connected' | 'disconnected';
  slots?: Array<[number, number]>; // 槽位范围
}

// Redis 集群信息
export interface RedisClusterInfo {
  cluster_state: 'ok' | 'fail';
  cluster_slots_assigned: number;
  cluster_slots_ok: number;
  cluster_slots_pfail: number;
  cluster_slots_fail: number;
  cluster_known_nodes: number;
  cluster_size: number;
  nodes: RedisClusterNode[];
}

// Redis 慢查询日志
export interface RedisSlowLog {
  id: number;
  timestamp: number;
  execution_time: number; // 微秒
  command: string[];
  client_ip?: string;
  client_name?: string;
}

// Redis 配置项
export interface RedisConfig {
  [key: string]: string | number | boolean;
}

// Redis 监控数据
export interface RedisMonitorData {
  timestamp: number;
  command: string;
  database: number;
  client: string;
}

// Redis 发布/订阅消息
export interface RedisPubSubMessage {
  channel: string;
  message: string;
  timestamp: number;
}

// Redis 事务
export interface RedisTransaction {
  id: string;
  commands: string[];
  queued: boolean;
  executed: boolean;
  results?: any[];
  error?: string;
}

// Redis 脚本
export interface RedisScript {
  id: string;
  name: string;
  content: string;
  sha1: string;
  created_at: Date;
  last_used?: Date;
}

// Redis 键搜索选项
export interface RedisKeySearchOptions {
  pattern: string;
  type?: RedisKeyType;
  minTtl?: number;
  maxTtl?: number;
  minSize?: number;
  maxSize?: number;
  limit?: number;
}

// Redis 批量操作选项
export interface RedisBatchOptions {
  batchSize: number;
  parallel: boolean;
  stopOnError: boolean;
  progressCallback?: (processed: number, total: number) => void;
}

// Redis 导入/导出选项
export interface RedisImportExportOptions {
  format: 'redis' | 'json' | 'csv';
  includeKeys?: string[];
  excludeKeys?: string[];
  includeTtl?: boolean;
  compression?: boolean;
}

// Redis 备份信息
export interface RedisBackup {
  id: string;
  name: string;
  connection_id: number;
  database: number;
  file_path: string;
  file_size: number;
  key_count: number;
  created_at: Date;
  checksum?: string;
}