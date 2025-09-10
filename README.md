# Redis Manager | Redis 管理器

[English](#english) | [中文](#中文)

---

## English

### 🚀 Overview

Redis Manager is a cross-platform desktop Redis management tool built with Tauri + Vue 3 + TypeScript. It provides an intuitive graphical interface for managing Redis databases with features like connection management, key-value operations, and real-time monitoring.

### ✨ Features

- **🔗 Connection Management**: Create, edit, delete, and test multiple Redis server connections
- **🔍 Key-Value Browser**: Tree-structured display of Redis keys with namespace organization
- **📊 Data Type Recognition**: Auto-detection of Redis data types (String, Hash, List, Set, ZSet)
- **⏱️ TTL Management**: View and modify key expiration times
- **📝 Data Operations**: Read, modify, and delete operations for different data types
- **📈 Real-time Monitoring**: Redis server information and statistics
- **🎨 Modern UI**: Dark theme with responsive design using Naive UI
- **🔒 Secure**: Local data storage with SQLite persistence

### 🛠️ Tech Stack

**Frontend:**
- Vue 3 (Composition API)
- TypeScript
- Naive UI (Component Library)
- Monaco Editor (Code Editor)
- Vite (Build Tool)

**Backend:**
- Rust
- Tauri (Desktop Framework)
- SQLite (Local Database)
- Redis Client Library

### 📦 Installation

#### Prerequisites
- Node.js (>= 16.0)
- Rust (>= 1.70)
- Yarn or npm

#### Development Setup

1. **Clone the repository**
   ```bash
   git clone <repository-url>
   cd redis-manager
   ```

2. **Install dependencies**
   ```bash
   yarn install
   # or
   npm install
   ```

3. **Install Tauri CLI**
   ```bash
   cargo install tauri-cli
   ```

4. **Start development server**
   ```bash
   yarn tauri dev
   # or
   npm run tauri dev
   ```

### 🔧 Build

#### Development Build
```bash
yarn dev
# or
npm run dev
```

#### Production Build
```bash
yarn tauri build
# or
npm run tauri build
```

### 📁 Project Structure

```
redis-manager/
├── src/                    # Frontend Vue.js application
│   ├── components/         # Vue components
│   ├── pages/             # Page components
│   ├── api/               # API interface layer
│   ├── types/             # TypeScript type definitions
│   └── plugins/           # Vue plugins
├── src-tauri/             # Backend Rust application
│   ├── src/
│   │   ├── application/   # Application services
│   │   ├── domain/        # Domain models
│   │   ├── infrastructure/# Infrastructure layer
│   │   └── interfaces/    # Command interfaces
│   └── Cargo.toml
├── package.json
└── README.md
```

### 🎯 Usage

1. **Create Connection**: Click "New" to add a Redis server connection
2. **Test Connection**: Use the "Test" button to verify connectivity
3. **Browse Keys**: Expand connections to view database keys in tree structure
4. **Edit Values**: Click on keys to view and edit their values
5. **Manage TTL**: Set or modify key expiration times
6. **Monitor Server**: View Redis server information and statistics

### 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

### 📄 License

This project is licensed under the MIT License.

---

## 中文

### 🚀 项目概述

Redis Manager 是一个基于 Tauri + Vue 3 + TypeScript 构建的跨平台桌面 Redis 管理工具。它提供直观的图形界面来管理 Redis 数据库，包括连接管理、键值操作和实时监控等功能。

### ✨ 功能特性

- **🔗 连接管理**: 创建、编辑、删除和测试多个 Redis 服务器连接
- **🔍 键值浏览**: 树形结构展示 Redis 键，支持命名空间组织
- **📊 数据类型识别**: 自动识别 Redis 数据类型（String、Hash、List、Set、ZSet）
- **⏱️ TTL 管理**: 查看和修改键的过期时间
- **📝 数据操作**: 支持不同数据类型的读取、修改和删除操作
- **📈 实时监控**: Redis 服务器信息和统计数据
- **🎨 现代化 UI**: 使用 Naive UI 的深色主题和响应式设计
- **🔒 安全性**: 本地数据存储，SQLite 持久化

### 🛠️ 技术栈

**前端:**
- Vue 3 (组合式 API)
- TypeScript
- Naive UI (组件库)
- Monaco Editor (代码编辑器)
- Vite (构建工具)

**后端:**
- Rust
- Tauri (桌面应用框架)
- SQLite (本地数据库)
- Redis 客户端库

### 📦 安装说明

#### 环境要求
- Node.js (>= 16.0)
- Rust (>= 1.70)
- Yarn 或 npm

#### 开发环境设置

1. **克隆仓库**
   ```bash
   git clone <repository-url>
   cd redis-manager
   ```

2. **安装依赖**
   ```bash
   yarn install
   # 或
   npm install
   ```

3. **安装 Tauri CLI**
   ```bash
   cargo install tauri-cli
   ```

4. **启动开发服务器**
   ```bash
   yarn tauri dev
   # 或
   npm run tauri dev
   ```

### 🔧 构建

#### 开发构建
```bash
yarn dev
# 或
npm run dev
```

#### 生产构建
```bash
yarn tauri build
# 或
npm run tauri build
```

### 📁 项目结构

```
redis-manager/
├── src/                    # 前端 Vue.js 应用
│   ├── components/         # Vue 组件
│   ├── pages/             # 页面组件
│   ├── api/               # API 接口层
│   ├── types/             # TypeScript 类型定义
│   └── plugins/           # Vue 插件
├── src-tauri/             # 后端 Rust 应用
│   ├── src/
│   │   ├── application/   # 应用服务层
│   │   ├── domain/        # 领域模型
│   │   ├── infrastructure/# 基础设施层
│   │   └── interfaces/    # 命令接口
│   └── Cargo.toml
├── package.json
└── README.md
```

### 🎯 使用说明

1. **创建连接**: 点击"新建"添加 Redis 服务器连接
2. **测试连接**: 使用"测试"按钮验证连接性
3. **浏览键值**: 展开连接以查看数据库键的树形结构
4. **编辑值**: 点击键查看和编辑其值
5. **管理 TTL**: 设置或修改键的过期时间
6. **监控服务器**: 查看 Redis 服务器信息和统计数据

### 💡 推荐的 IDE 设置

- [VS Code](https://code.visualstudio.com/) + [Volar](https://marketplace.visualstudio.com/items?itemName=Vue.volar) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

### 🤝 贡献

欢迎贡献！请随时提交 Pull Request。

### 📄 许可证

本项目基于 MIT 许可证开源。
