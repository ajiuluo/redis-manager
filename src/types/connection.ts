// Redis连接配置接口
export interface Connection {
	id?: number;
	host?: string;
	port?: number | null;
	username?: string | null;
	password?: string | null;
	connectionName?: string | null;
	separator?: string;
	// 高级配置
	timeout?: number; // 连接超时时间（毫秒）
	ssl?: boolean; // 是否使用SSL/TLS
	verifyCert?: boolean; // 是否验证SSL证书
	maxRetries?: number; // 最大重试次数
	retryDelay?: number; // 重试延迟（毫秒）
}

// 连接状态
export interface ConnectionStatus {
	id: number;
	connected: boolean;
	lastConnected?: Date;
	error?: string;
	ping?: number; // 延迟（毫秒）
}

// 连接测试结果
export interface ConnectionTestResult {
	success: boolean;
	message: string;
	ping?: number;
	error?: string;
}

// 连接统计信息
export interface ConnectionStats {
	totalCommands: number;
	connectedClients: number;
	usedMemory: number;
	totalKeys: number;
	uptime: number;
}
