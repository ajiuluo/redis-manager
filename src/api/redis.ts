import { ApiErrorHandler, type ApiError } from "./connection";

// Redis数据类型定义
export interface RedisKeyInfo {
  key: string;
  type: string;
  ttl: number;
  size: number;
}

export interface ZSetMember {
  member: string;
  score: number;
}

export interface ZSetRange {
  members: ZSetMember[];
  total_count: number;
}

export interface RedisServerInfo {
  version: string;
  mode: string;
  os: string;
  arch_bits: number;
  memory: {
    used: number;
    total: number;
    peak: number;
  };
  clients: {
    connected: number;
    max: number;
  };
  stats: {
    total_commands_processed: number;
    total_connections_received: number;
  };
}

export interface RedisTreeNode {
  key: string;
  label: string;
  type: 'folder' | 'key';
  children?: RedisTreeNode[];
}

// Redis API类
class RedisAPI {
  /**
   * 获取键列表
   */
  async keys(connectionId: number, database: number, pattern: string = '*'): Promise<string[]> {
    this.validateConnectionParams(connectionId, database);
    
    try {
      return await ApiErrorHandler.safeInvoke<string[]>(
        "command_keys",
        { id: connectionId, db: database, pattern }
      );
    } catch (error) {
      console.error('获取键列表失败:', error);
      throw error;
    }
  }

  /**
   * 获取树形结构的键列表
   */
  async keysTree(connectionId: number, database: number): Promise<RedisTreeNode[]> {
    this.validateConnectionParams(connectionId, database);
    
    try {
      return await ApiErrorHandler.safeInvoke<RedisTreeNode[]>(
        "command_keys_tree",
        { id: connectionId, db: database }
      );
    } catch (error) {
      console.error('获取树形键列表失败:', error);
      throw error;
    }
  }

  /**
   * 获取键值
   */
  async getValue(connectionId: number, database: number, key: string): Promise<string> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<string>(
        "command_get_value",
        { id: connectionId, db: database, key }
      );
    } catch (error) {
      console.error('获取键值失败:', error);
      throw error;
    }
  }

  /**
   * 设置键值
   */
  async setValue(connectionId: number, database: number, key: string, value: string, ttl?: number): Promise<void> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    try {
      await ApiErrorHandler.safeInvoke<void>(
        "command_set_value",
        { id: connectionId, db: database, key, value, ttl }
      );
    } catch (error) {
      console.error('设置键值失败:', error);
      throw error;
    }
  }

  /**
   * 删除键
   */
  async deleteKey(connectionId: number, database: number, key: string): Promise<number> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<number>(
        "command_delete_key",
        { id: connectionId, db: database, key }
      );
    } catch (error) {
      console.error('删除键失败:', error);
      throw error;
    }
  }

  /**
   * 获取键的TTL
   */
  async getTTL(connectionId: number, database: number, key: string): Promise<number> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<number>(
        "command_ttl",
        { id: connectionId, db: database, key }
      );
    } catch (error) {
      console.error('获取TTL失败:', error);
      throw error;
    }
  }

  /**
   * 获取数据库键数量
   */
  async getDbSize(connectionId: number, database: number): Promise<number> {
    this.validateConnectionParams(connectionId, database);

    try {
      return await ApiErrorHandler.safeInvoke<number>(
        "command_db_size",
        { id: connectionId, db: database }
      );
    } catch (error) {
      console.error('获取数据库大小失败:', error);
      throw error;
    }
  }

  /**
   * 获取键的类型
   */
  async getKeyType(connectionId: number, database: number, key: string): Promise<string> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<string>(
        "command_key_type",
        { id: connectionId, db: database, key }
      );
    } catch (error) {
      console.error('获取键类型失败:', error);
      throw error;
    }
  }

  /**
   * 获取服务器信息
   */
  async getServerInfo(connectionId: number): Promise<RedisServerInfo> {
    if (!connectionId || connectionId <= 0) {
      throw {
        code: 'VALIDATION_ERROR',
        message: '无效的连接ID'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<RedisServerInfo>(
        "command_info",
        { id: connectionId }
      );
    } catch (error) {
      console.error('获取服务器信息失败:', error);
      throw error;
    }
  }

  /**
   * 关闭连接
   */
  async closeConnection(connectionId: number): Promise<void> {
    if (!connectionId || connectionId <= 0) {
      throw {
        code: 'VALIDATION_ERROR',
        message: '无效的连接ID'
      } as ApiError;
    }

    try {
      await ApiErrorHandler.safeInvoke<void>(
        "command_close_connection",
        { id: connectionId }
      );
    } catch (error) {
      console.error('关闭连接失败:', error);
      throw error;
    }
  }

  /**
   * 测试连接
   */
  async testConnection(connectionId: number): Promise<boolean> {
    if (!connectionId || connectionId <= 0) {
      throw {
        code: 'VALIDATION_ERROR',
        message: '无效的连接ID'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<boolean>(
        "command_ping",
        { id: connectionId }
      );
    } catch (error) {
      console.error('测试连接失败:', error);
      throw error;
    }
  }

  /**
   * 获取数据库列表
   */
  async getDatabases(connectionId: number): Promise<number[]> {
    if (!connectionId || connectionId <= 0) {
      throw {
        code: 'VALIDATION_ERROR',
        message: '无效的连接ID'
      } as ApiError;
    }

    try {
      // 默认返回 0-15 数据库，实际应该根据服务器配置返回
      return Array.from({ length: 16 }, (_, i) => i);
    } catch (error) {
      console.error('获取数据库列表失败:', error);
      // 如果获取信息失败，返回默认数据库
      return Array.from({ length: 16 }, (_, i) => i);
    }
  }

  // ZSet Operations
  /**
   * 获取ZSet的成员和分数（正序）
   */
  async zrangeWithScores(connectionId: number, database: number, key: string, start: number = 0, stop: number = -1): Promise<ZSetRange> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<ZSetRange>(
        "command_zrange_with_scores",
        { id: connectionId, db: database, key, start, stop }
      );
    } catch (error) {
      console.error('获取ZSet成员失败:', error);
      throw error;
    }
  }

  /**
   * 获取ZSet的成员和分数（倒序）
   */
  async zrevrangeWithScores(connectionId: number, database: number, key: string, start: number = 0, stop: number = -1): Promise<ZSetRange> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<ZSetRange>(
        "command_zrevrange_with_scores",
        { id: connectionId, db: database, key, start, stop }
      );
    } catch (error) {
      console.error('获取ZSet成员失败(倒序):', error);
      throw error;
    }
  }

  /**
   * 向ZSet添加成员
   */
  async zadd(connectionId: number, database: number, key: string, score: number, member: string): Promise<number> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    if (!member || member.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '成员名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<number>(
        "command_zadd",
        { id: connectionId, db: database, key, score, member }
      );
    } catch (error) {
      console.error('添加ZSet成员失败:', error);
      throw error;
    }
  }

  /**
   * 从LSet删除成员
   */
  async zrem(connectionId: number, database: number, key: string, member: string): Promise<number> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    if (!member || member.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '成员名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<number>(
        "command_zrem",
        { id: connectionId, db: database, key, member }
      );
    } catch (error) {
      console.error('删除ZSet成员失败:', error);
      throw error;
    }
  }

  /**
   * 获取ZSet成员的分数
   */
  async zscore(connectionId: number, database: number, key: string, member: string): Promise<number | null> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    if (!member || member.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '成员名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<number | null>(
        "command_zscore",
        { id: connectionId, db: database, key, member }
      );
    } catch (error) {
      console.error('获取ZSet成员分数失败:', error);
      throw error;
    }
  }

  /**
   * 获取ZSet的成员数量
   */
  async zcard(connectionId: number, database: number, key: string): Promise<number> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<number>(
        "command_zcard",
        { id: connectionId, db: database, key }
      );
    } catch (error) {
      console.error('获取ZSet数量失败:', error);
      throw error;
    }
  }

  // List Operations
  /**
   * 从List头部添加元素
   */
  async lpush(connectionId: number, database: number, key: string, value: string): Promise<number> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<number>(
        "command_lpush",
        { id: connectionId, db: database, key, value }
      );
    } catch (error) {
      console.error('List头部添加元素失败:', error);
      throw error;
    }
  }

  /**
   * 从List尾部添加元素
   */
  async rpush(connectionId: number, database: number, key: string, value: string): Promise<number> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<number>(
        "command_rpush",
        { id: connectionId, db: database, key, value }
      );
    } catch (error) {
      console.error('List尾部添加元素失败:', error);
      throw error;
    }
  }

  /**
   * 设置List指定索引的元素值
   */
  async lset(connectionId: number, database: number, key: string, index: number, value: string): Promise<void> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    try {
      await ApiErrorHandler.safeInvoke<void>(
        "command_lset",
        { id: connectionId, db: database, key, index, value }
      );
    } catch (error) {
      console.error('设置List元素失败:', error);
      throw error;
    }
  }

  /**
   * 删除List中的元素
   */
  async lrem(connectionId: number, database: number, key: string, count: number, value: string): Promise<number> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<number>(
        "command_lrem",
        { id: connectionId, db: database, key, count, value }
      );
    } catch (error) {
      console.error('删除List元素失败:', error);
      throw error;
    }
  }

  // Set Operations
  /**
   * 向Set添加成员
   */
  async sadd(connectionId: number, database: number, key: string, member: string): Promise<number> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    if (!member || member.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '成员值不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<number>(
        "command_sadd",
        { id: connectionId, db: database, key, member }
      );
    } catch (error) {
      console.error('添加Set成员失败:', error);
      throw error;
    }
  }

  /**
   * 从Set删除成员
   */
  async srem(connectionId: number, database: number, key: string, member: string): Promise<number> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    if (!member || member.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '成员值不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<number>(
        "command_srem",
        { id: connectionId, db: database, key, member }
      );
    } catch (error) {
      console.error('删除Set成员失败:', error);
      throw error;
    }
  }

  // Hash Operations
  /**
   * 设置Hash字段值
   */
  async hset(connectionId: number, database: number, key: string, field: string, value: string): Promise<number> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    if (!field || field.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '字段名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<number>(
        "command_hset",
        { id: connectionId, db: database, key, field, value }
      );
    } catch (error) {
      console.error('设置Hash字段失败:', error);
      throw error;
    }
  }

  /**
   * 获取Hash字段值
   */
  async hget(connectionId: number, database: number, key: string, field: string): Promise<string | null> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    if (!field || field.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '字段名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<string | null>(
        "command_hget",
        { id: connectionId, db: database, key, field }
      );
    } catch (error) {
      console.error('获取Hash字段失败:', error);
      throw error;
    }
  }

  /**
   * 删除Hash字段
   */
  async hdel(connectionId: number, database: number, key: string, field: string): Promise<number> {
    this.validateConnectionParams(connectionId, database);
    
    if (!key || key.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '键名不能为空'
      } as ApiError;
    }

    if (!field || field.trim() === '') {
      throw {
        code: 'VALIDATION_ERROR',
        message: '字段名不能为空'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<number>(
        "command_hdel",
        { id: connectionId, db: database, key, field }
      );
    } catch (error) {
      console.error('删除Hash字段失败:', error);
      throw error;
    }
  }

  /**
   * 验证连接参数
   */
  private validateConnectionParams(connectionId: number, database: number): void {
    if (!connectionId || connectionId <= 0) {
      throw {
        code: 'VALIDATION_ERROR',
        message: '无效的连接ID'
      } as ApiError;
    }

    if (database < 0 || database > 15) {
      throw {
        code: 'VALIDATION_ERROR',
        message: '数据库索引必须在0-15之间'
      } as ApiError;
    }
  }
}

// 导出单例实例
const redisApi = new RedisAPI();
export default redisApi;
