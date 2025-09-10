// 通用类型定义

// API 响应类型
export interface ApiResponse<T = any> {
  success: boolean;
  data?: T;
  message?: string;
  error?: ApiError;
  timestamp?: number;
}

// API 错误类型
export interface ApiError {
  code: string;
  message: string;
  details?: any;
  stack?: string;
}

// 分页参数
export interface PaginationParams {
  page: number;
  pageSize: number;
  total?: number;
}

// 分页响应
export interface PaginatedResponse<T> {
  items: T[];
  pagination: {
    page: number;
    pageSize: number;
    total: number;
    totalPages: number;
  };
}

// 排序参数
export interface SortParams {
  field: string;
  order: 'asc' | 'desc';
}

// 搜索参数
export interface SearchParams {
  query: string;
  fields?: string[];
  exact?: boolean;
}

// 加载状态
export interface LoadingState {
  loading: boolean;
  message?: string;
  progress?: number;
}

// 操作结果
export interface OperationResult {
  success: boolean;
  message: string;
  data?: any;
  error?: ApiError;
}

// 键值对类型
export interface KeyValuePair {
  key: string;
  value: any;
}

// 树节点接口
export interface TreeNode {
  key: string;
  label: string;
  children?: TreeNode[];
  isLeaf?: boolean;
  icon?: string;
  disabled?: boolean;
}

// 菜单项接口
export interface MenuItem {
  key: string;
  label: string;
  icon?: string;
  disabled?: boolean;
  children?: MenuItem[];
  onClick?: () => void;
}

// 按钮配置
export interface ButtonConfig {
  key: string;
  label: string;
  type?: 'primary' | 'secondary' | 'success' | 'warning' | 'error' | 'info';
  icon?: any;
  disabled?: boolean;
  loading?: boolean;
  tooltip?: string;
  onClick: () => void;
}

// 表单字段配置
export interface FormField {
  name: string;
  label: string;
  type: 'text' | 'password' | 'number' | 'select' | 'textarea' | 'switch' | 'date';
  required?: boolean;
  placeholder?: string;
  options?: Array<{ label: string; value: any }>;
  rules?: Array<any>;
  disabled?: boolean;
}

// 表格列配置
export interface TableColumn {
  key: string;
  title: string;
  dataIndex?: string;
  width?: number;
  align?: 'left' | 'center' | 'right';
  sortable?: boolean;
  fixed?: 'left' | 'right';
  render?: (text: any, record: any, index: number) => any;
}

// 主题配置
export interface ThemeConfig {
  mode: 'light' | 'dark';
  primaryColor: string;
  borderRadius: number;
  fontSize: number;
}

// 应用设置
export interface AppSettings {
  theme: ThemeConfig;
  language: string;
  autoSave: boolean;
  confirmDelete: boolean;
  maxConnections: number;
  connectionTimeout: number;
}

// 日志级别
export type LogLevel = 'debug' | 'info' | 'warn' | 'error';

// 日志记录
export interface LogEntry {
  id: string;
  timestamp: Date;
  level: LogLevel;
  message: string;
  category?: string;
  data?: any;
}

// 事件类型
export interface AppEvent {
  type: string;
  payload?: any;
  timestamp: Date;
}

// 用户偏好设置
export interface UserPreferences {
  editorTheme: 'light' | 'dark';
  fontSize: number;
  wordWrap: boolean;
  showLineNumbers: boolean;
  autoFormat: boolean;
  confirmActions: boolean;
}