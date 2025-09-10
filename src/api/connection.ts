import { invoke } from "@tauri-apps/api/core";
import type { Connection } from "../types/connection";

// API错误类型定义
export interface ApiError {
  code: string;
  message: string;
  details?: any;
}

// API响应包装器
export interface ApiResponse<T = any> {
  success: boolean;
  data?: T;
  error?: ApiError;
}

// 错误处理工具
class ApiErrorHandler {
  static handle(error: any): ApiError {
    if (typeof error === 'string') {
      return {
        code: 'UNKNOWN_ERROR',
        message: error
      };
    }
    
    if (error?.code && error?.message) {
      return error as ApiError;
    }
    
    return {
      code: 'UNKNOWN_ERROR',
      message: error?.message || '未知错误',
      details: error
    };
  }
  
  static async safeInvoke<T>(command: string, args?: any): Promise<T> {
    try {
      const result = await invoke<T>(command, args);
      return result;
    } catch (error) {
      throw ApiErrorHandler.handle(error);
    }
  }
}

// 连接API类
class ConnectionAPI {
  /**
   * 获取所有连接列表
   */
  async getConnections(): Promise<Connection[]> {
    try {
      return await ApiErrorHandler.safeInvoke<Connection[]>(
        "command_get_connections"
      );
    } catch (error) {
      console.error('获取连接列表失败:', error);
      throw error;
    }
  }

  /**
   * 创建新连接
   */
  async createConnection(conn: Connection): Promise<Connection> {
    if (!conn.host || !conn.port) {
      throw {
        code: 'VALIDATION_ERROR',
        message: '主机地址和端口号是必填项'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<Connection>(
        "command_create_connection",
        { conn }
      );
    } catch (error) {
      console.error('创建连接失败:', error);
      throw error;
    }
  }

  /**
   * 删除连接
   */
  async deleteConnection(id: number): Promise<void> {
    if (!id || id <= 0) {
      throw {
        code: 'VALIDATION_ERROR',
        message: '无效的连接ID'
      } as ApiError;
    }

    try {
      await ApiErrorHandler.safeInvoke<void>(
        "command_delete_connection",
        { id }
      );
    } catch (error) {
      console.error('删除连接失败:', error);
      throw error;
    }
  }

  /**
   * 更新连接
   */
  async updateConnection(conn: Connection): Promise<Connection> {
    if (!conn.id) {
      throw {
        code: 'VALIDATION_ERROR',
        message: '连接ID不能为空'
      } as ApiError;
    }

    if (!conn.host || !conn.port) {
      throw {
        code: 'VALIDATION_ERROR',
        message: '主机地址和端口号是必填项'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<Connection>(
        "command_update_connection",
        { conn }
      );
    } catch (error) {
      console.error('更新连接失败:', error);
      throw error;
    }
  }

  /**
   * 测试连接
   */
  async testConnection(conn: Connection): Promise<boolean> {
    if (!conn.host || !conn.port) {
      throw {
        code: 'VALIDATION_ERROR',
        message: '主机地址和端口号是必填项'
      } as ApiError;
    }

    try {
      return await ApiErrorHandler.safeInvoke<boolean>(
        "command_test_connection",
        { conn }
      );
    } catch (error) {
      console.error('测试连接失败:', error);
      throw error;
    }
  }
}

// 导出单例实例
const connectionApi = new ConnectionAPI();
export default connectionApi;
export { ApiErrorHandler };
