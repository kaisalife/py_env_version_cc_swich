# PythonEnv 模块实现报告

> 更新日期: 2026-04-10  
> 版本: v3.12.3

## 概述

PythonEnv 模块是一个用于管理 Python 项目 `.env` 文件的完整解决方案。该模块允许用户：

- 添加和管理多个 Python 项目
- 自动扫描项目目录下的 `.env` 文件
- 配置字段映射（将统一的 URL/API Key/Model 字段映射到实际的 `.env 变量名`）
- 批量同步配置值到多个 `.env` 文件

## 架构设计

```
┌─────────────────────────────────────────────────────────────┐
│                      Frontend (React)                        │
├─────────────────────────────────────────────────────────────┤
│  PythonProjectList.tsx                                      │
│  ├── PythonProjectCard.tsx (项目卡片，展开同步)              │
│  └── PythonProjectForm.tsx (添加/编辑表单)                   │
├─────────────────────────────────────────────────────────────┤
│  lib/api/pythonenv.ts (Tauri IPC 封装)                      │
└───────────────────────┬─────────────────────────────────────┘
                        │ invoke()
┌───────────────────────▼─────────────────────────────────────┐
│                 Backend (Rust/Tauri)                         │
├─────────────────────────────────────────────────────────────┤
│  commands/pythonenv.rs (Tauri Commands)                     │
│  ├── list_python_projects                                    │
│  ├── get_python_project                                      │
│  ├── add_python_project                                      │
│  ├── update_python_project                                   │
│  ├── delete_python_project                                   │
│  ├── scan_project_env_files                                  │
│  ├── read_project_env_file                                   │
│  └── sync_to_env_files                                       │
├─────────────────────────────────────────────────────────────┤
│  services/pythonenv/env_manager.rs (业务逻辑)               │
│  ├── scan_env_files() - 递归扫描 .env 文件                   │
│  ├── read_env_file() - 读取并解析 .env                       │
│  └── write_env_fields() - 原子写入（保留注释/空行）          │
├─────────────────────────────────────────────────────────────┤
│  database/dao/pythonenv.rs (数据访问层)                      │
│  ├── PythonProject 结构体                                    │
│  ├── FieldMapping 结构体                                     │
│  └── CRUD 操作                                               │
└───────────────────────┬─────────────────────────────────────┘
                        │
┌───────────────────────▼─────────────────────────────────────┐
│                   SQLite Database                            │
│  python_projects 表                                          │
│  ├── id (TEXT PRIMARY KEY)                                  │
│  ├── name (TEXT)                                            │
│  ├── path (TEXT)                                            │
│  ├── env_files (TEXT, JSON)                                 │
│  ├── field_mapping (TEXT, JSON)                             │
│  ├── values (TEXT, JSON)                                    │
│  ├── created_at (INTEGER)                                   │
│  └── updated_at (INTEGER)                                   │
└─────────────────────────────────────────────────────────────┘
```

## 数据模型

### Rust 结构体

```rust
// database/dao/pythonenv.rs

/// 字段映射配置
pub struct FieldMapping {
    pub url: Option<String>,        // 如 "OPENAI_BASE_URL"
    pub api_key: Option<String>,    // 如 "OPENAI_API_KEY"
    pub model_name: Option<String>, // 如 "MODEL_NAME"
}

/// Python 项目配置
pub struct PythonProject {
    pub id: String,
    pub name: String,
    pub path: String,
    pub env_files: Vec<String>,      // 相对路径列表
    pub field_mapping: FieldMapping, // 字段映射
    pub values: HashMap<String, String>, // 要写入的值
    pub created_at: i64,
    pub updated_at: i64,
}
```

### TypeScript 类型

```typescript
// src/types.ts

export interface FieldMapping {
  url: string | null;
  apiKey: string | null;
  modelName: string | null;
}

export interface PythonProject {
  id: string;
  name: string;
  path: string;
  envFiles: string[];
  fieldMapping: FieldMapping;
  values: Record<string, string>;
  createdAt: number;
  updatedAt: number;
}
```

## 核心功能

### 1. .env 文件扫描

递归扫描项目目录，识别所有 `.env` 文件：

- 匹配模式: `.env`, `.env.local`, `.env.development`, `.env.production.local` 等
- 自动跳过: `node_modules`, `venv`, `.git`, `__pycache__`, `dist`, `build`, `target` 等目录
- 返回相对于项目根目录的路径

```rust
// services/pythonenv/env_manager.rs

pub fn scan_env_files(project_path: &Path) -> Result<Vec<String>, AppError> {
    // 递归扫描，返回相对路径列表
}
```

### 2. .env 文件读取

解析 `.env` 文件为键值对：

- 支持格式: `KEY=value`, `KEY="value"`, `KEY='value'`
- 自动移除行尾注释: `KEY=value # comment`
- 跳过空行和注释行

### 3. .env 文件写入（原子操作）

智能写入指定字段，保留其他内容：

```rust
pub fn write_env_fields(path: &Path, fields: &HashMap<String, String>) -> Result<(), AppError>
```

**特点:**
- 只修改指定字段，保留未修改的内容
- 不存在的字段追加到文件末尾
- 保留注释和空行
- 原子写入：先写临时文件，再 rename

### 4. 批量同步

将配置值同步到多个 `.env` 文件：

```rust
// commands/pythonenv.rs

#[tauri::command]
pub async fn sync_to_env_files(
    state: State<'_, AppState>,
    project_id: String,
    selected_files: Vec<String>,
) -> Result<(), String>
```

**流程:**
1. 获取项目配置和字段映射
2. 根据 `field_mapping` 构建实际的键值对
3. 逐个写入选中的 `.env` 文件

## 数据库迁移

Schema 版本从 v6 升级到 v7：

```sql
-- schema.rs: migrate_v6_to_v7

CREATE TABLE IF NOT EXISTS python_projects (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    path TEXT NOT NULL,
    env_files TEXT NOT NULL DEFAULT '[]',
    field_mapping TEXT NOT NULL DEFAULT '{}',
    values TEXT NOT NULL DEFAULT '{}',
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_python_projects_path ON python_projects(path);
```

## 文件清单

### Backend (Rust)

| 文件路径 | 说明 |
|---------|------|
| `src-tauri/src/database/dao/pythonenv.rs` | DAO 层，PythonProject/FieldMapping 结构体定义 |
| `src-tauri/src/database/dao/mod.rs` | 添加 `pub mod pythonenv;` |
| `src-tauri/src/database/mod.rs` | 导出类型，更新 SCHEMA_VERSION = 7 |
| `src-tauri/src/database/schema.rs` | 添加 `migrate_v6_to_v7` 迁移函数 |
| `src-tauri/src/services/pythonenv/mod.rs` | 服务模块入口 |
| `src-tauri/src/services/pythonenv/env_manager.rs` | .env 文件操作逻辑 |
| `src-tauri/src/services/mod.rs` | 添加 `pub mod pythonenv;` |
| `src-tauri/src/commands/pythonenv.rs` | Tauri 命令定义 |
| `src-tauri/src/commands/mod.rs` | 添加 `pub mod pythonenv;` 和导出 |

### Frontend (TypeScript/React)

| 文件路径 | 说明 |
|---------|------|
| `src/types.ts` | PythonProject, FieldMapping 类型定义 |
| `src/lib/api/pythonenv.ts` | Tauri IPC API 封装 |
| `src/components/pythonenv/index.ts` | 组件导出 |
| `src/components/pythonenv/PythonProjectList.tsx` | 项目列表组件 |
| `src/components/pythonenv/PythonProjectCard.tsx` | 项目卡片组件（展开/同步） |
| `src/components/pythonenv/PythonProjectForm.tsx` | 添加/编辑表单 |
| `src/App.tsx` | 添加 "pythonenv" 路由 |
| `src/i18n/locales/zh.json` | 中文翻译 |
| `src/i18n/locales/en.json` | 英文翻译 |

## 错误处理

使用 `AppError` 统一错误处理：

```rust
// 正确的错误处理模式

// IO 错误 - 使用 IoContext
fs::read_dir(current).map_err(|e| AppError::IoContext {
    context: format!("Failed to read directory {:?}", current),
    source: e,
})?;

// 文件操作 - 使用 io() 辅助函数
fs::write(path, content).map_err(|e| AppError::io(path, e))?;

// 配置错误 - 使用 Config
path.strip_prefix(root).map_err(|e| AppError::Config(format!("Path prefix error: {}", e)))?;
```

## 使用流程

1. **添加项目**
   - 点击 "添加项目" 按钮
   - 选择 Python 项目目录
   - 系统自动扫描 `.env` 文件
   - 配置字段映射和要写入的值
   - 保存到数据库

2. **同步配置**
   - 展开项目卡片
   - 选择要同步的 `.env` 文件
   - 点击 "同步" 按钮
   - 系统根据字段映射将值写入选中的文件

3. **编辑/删除**
   - 编辑：修改项目配置
   - 删除：从数据库移除项目记录

## 国际化

支持中文和英文：

```json
// zh.json
{
  "pythonenv": {
    "title": "Python Env",
    "subtitle": "管理 Python 项目的 .env 文件",
    "addProject": "添加项目",
    "syncSuccess": "已同步 {{count}} 个文件",
    // ...
  }
}

// en.json
{
  "pythonenv": {
    "title": "Python Env",
    "subtitle": "Manage .env files for Python projects",
    "addProject": "Add Project",
    "syncSuccess": "Synced {{count}} files",
    // ...
  }
}
```

## 测试建议

1. **单元测试**
   ```bash
   cd src-tauri
   cargo test pythonenv
   ```

2. **集成测试**
   - 创建测试项目目录
   - 添加多个 `.env` 文件
   - 测试扫描、读取、写入功能

3. **端到端测试**
   - 启动应用: `pnpm dev`
   - 测试完整的添加、同步、编辑、删除流程

## 注意事项

1. **路径验证**: 添加项目时验证路径存在且为目录
2. **去重检查**: 同一路径不能重复添加项目
3. **原子写入**: 使用临时文件 + rename 模式防止写入失败导致数据丢失
4. **编码支持**: 默认使用 UTF-8 编码读写文件
5. **敏感信息**: API Key 在界面显示时自动遮蔽

## 后续优化建议

1. **文件监听**: 监听 `.env` 文件变化，自动更新数据库
2. **模板功能**: 支持保存常用配置为模板
3. **批量操作**: 支持多项目批量同步
4. **历史记录**: 记录同步历史，支持回滚
5. **环境切换**: 支持多套环境配置快速切换

---

**实现状态: ✅ 完成**

**编译验证:**
- Backend: `cargo check` 通过
- Frontend: 代码结构完整，类型定义正确
