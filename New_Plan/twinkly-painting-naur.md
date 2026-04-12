# PythonEnv 模块实现计划（详细教学版）

> 本文档不仅是实现计划，也是学习 Tauri 应用开发的教程。每个部分都会解释"为什么这样设计"和"如何理解"。

---

## 目录

1. [核心需求分析](#核心需求分析)
2. [架构设计理念](#架构设计理念)
3. [数据模型详解](#数据模型详解)
4. [数据库层详解](#数据库层详解)
5. [服务层详解](#服务层详解)
6. [命令层详解](#命令层详解)
7. [前端层详解](#前端层详解)
8. [完整数据流](#完整数据流)
9. [常见问题与解决方案](#常见问题与解决方案)

---

## 核心需求分析

### 用户故事

作为一个 Python 项目开发者，我经常需要在不同的 `.env` 文件中切换 API 配置：
- 开发环境用 `OPENAI_API_KEY=sk-test-xxx`
- 生产环境用 `OPENAI_API_KEY=sk-prod-xxx`
- 不同项目可能用不同的字段名，比如 `AZURE_OPENAI_KEY` 或 `ANTHROPIC_API_KEY`

**痛点**：
1. 每次切换都要手动编辑多个 `.env` 文件
2. 不同项目字段名不同，容易写错
3. 修改时可能不小心删除其他配置

### 解决方案

创建一个集中管理的工具：
- 一次配置，多项目复用
- 字段名映射：统一名称 → 项目实际字段名
- 批量写入：一键同步到选中的 `.env` 文件
- 安全写入：只改目标字段，保留其他内容

---

## 架构设计理念

### 分层架构

本项目采用经典的**三层架构**：

```
┌─────────────────────────────────────────────────────────┐
│                     前端 (Frontend)                      │
│         React + TypeScript + TanStack Query             │
│                                                         │
│  职责：UI 渲染、用户交互、状态管理                          │
└───────────────────────┬─────────────────────────────────┘
                        │ Tauri IPC (进程间通信)
┌───────────────────────▼─────────────────────────────────┐
│                   命令层 (Commands)                      │
│              Tauri Command Handlers                     │
│                                                         │
│  职责：接收前端调用，参数验证，调用服务层                      │
└───────────────────────┬─────────────────────────────────┘
                        │
┌───────────────────────▼─────────────────────────────────┐
│                   服务层 (Services)                      │
│              Business Logic Layer                       │
│                                                         │
│  职责：业务逻辑、文件操作、数据转换                          │
└───────────────────────┬─────────────────────────────────┘
                        │
┌───────────────────────▼─────────────────────────────────┐
│                  数据访问层 (DAO)                         │
│              Data Access Object                         │
│                                                         │
│  职责：数据库 CRUD，SQL 封装                               │
└───────────────────────┬─────────────────────────────────┘
                        │
┌───────────────────────▼─────────────────────────────────┐
│                    SQLite 数据库                         │
│              ~/.cc-switch/cc-switch.db                  │
└─────────────────────────────────────────────────────────┘
```

### 为什么要分层？

| 好处 | 说明 |
|------|------|
| **关注点分离** | 每层只做一件事，代码更清晰 |
| **可测试性** | 可以单独测试每一层 |
| **可维护性** | 修改数据库不影响业务逻辑 |
| **可复用性** | 服务层可以被多个命令复用 |

### 目录结构映射

```
src-tauri/src/
├── commands/           # 命令层：处理前端请求
│   ├── mod.rs         # 导出所有命令
│   ├── providers.rs   # Provider 相关命令
│   ├── pythonenv.rs   # 【新增】PythonEnv 命令
│   └── ...
│
├── services/           # 服务层：业务逻辑
│   ├── mod.rs         # 导出所有服务
│   ├── provider_service.rs
│   ├── pythonenv/     # 【新增】PythonEnv 服务
│   │   ├── mod.rs
│   │   └── env_manager.rs
│   └── ...
│
├── database/           # 数据访问层
│   ├── mod.rs         # Database 结构体
│   ├── schema.rs      # 表结构、迁移
│   ├── dao/           # DAO 实现
│   │   ├── mod.rs
│   │   ├── providers.rs
│   │   └── pythonenv.rs  # 【新增】
│   └── ...
│
└── lib.rs              # 入口：注册所有命令
```

---

## 数据模型详解

### 核心概念

**PythonProject** 代表一个 Python 项目：

```typescript
// TypeScript 类型定义（前端使用）
interface PythonProject {
  id: string;           // 唯一标识符，使用 UUID
  name: string;         // 项目名称，用户可自定义
  path: string;         // 项目根目录的绝对路径

  // 扫描到的 .env 文件列表（相对于项目根目录）
  // 例如：[".env", "backend/.env", "frontend/.env.local"]
  env_files: string[];

  // 字段名映射：统一名称 → 实际字段名
  field_mapping: {
    url: string | null;        // 例如 "OPENAI_BASE_URL"
    api_key: string | null;    // 例如 "OPENAI_API_KEY"
    model_name: string | null; // 例如 "MODEL_NAME"
  };

  // 要写入的值（用户填写）
  values: {
    url?: string;        // API URL
    api_key?: string;    // API Key
    model_name?: string; // 模型名称
  };

  created_at: number;   // 创建时间（Unix 时间戳，毫秒）
  updated_at: number;   // 更新时间
}
```

### 为什么用相对路径？

`env_files` 存储的是相对于项目根目录的路径，原因：

1. **可移植性**：如果项目移动到其他目录，路径仍然有效
2. **跨平台**：避免 Windows/Unix 路径格式差异
3. **简洁性**：存储 `.env` 比存储 `/home/user/projects/myapp/.env` 更短

### 为什么用 JSON 存储复杂字段？

SQLite 不原生支持数组或对象类型，所以用 JSON 字符串存储：

```sql
env_files TEXT NOT NULL DEFAULT '[]',       -- 存储 ["a", "b"]
field_mapping TEXT NOT NULL DEFAULT '{}',   -- 存储 {"url": "XXX"}
values TEXT NOT NULL DEFAULT '{}',          -- 存储 {"api_key": "sk-xxx"}
```

Rust 侧用 `serde_json` 进行序列化/反序列化。

---

## 数据库层详解

### 表结构设计

```sql
CREATE TABLE python_projects (
  id TEXT PRIMARY KEY,                        -- UUID，主键
  name TEXT NOT NULL,                         -- 项目名称
  path TEXT NOT NULL,                         -- 项目根路径
  env_files TEXT NOT NULL DEFAULT '[]',       -- JSON 数组
  field_mapping TEXT NOT NULL DEFAULT '{}',   -- JSON 对象
  values TEXT NOT NULL DEFAULT '{}',          -- JSON 对象
  created_at INTEGER NOT NULL,                -- 创建时间
  updated_at INTEGER NOT NULL                 -- 更新时间
);

-- 路径索引：快速查找某个路径是否已存在项目
CREATE INDEX idx_python_projects_path ON python_projects(path);
```

### 为什么需要索引？

```sql
CREATE INDEX idx_python_projects_path ON python_projects(path);
```

当用户尝试添加一个已存在的项目路径时，需要快速检查：

```rust
// 有索引：O(log n) 查找
SELECT * FROM python_projects WHERE path = '/path/to/project';

// 无索引：O(n) 全表扫描
```

### Schema 迁移机制

**核心概念**：数据库需要随版本升级，迁移机制确保旧数据库能自动升级到新结构。

**文件位置**：`src-tauri/src/database/schema.rs`

**现有版本**：根据文件第 1461 行，当前最新版本是 **v6**

**需要新增**：v7（python_projects 表）

```rust
// schema.rs 中的关键常量
const SCHEMA_VERSION: u32 = 7;  // 从 6 改为 7

// 迁移函数命名规范：migrate_v{旧版本}_to_v{新版本}
fn migrate_v6_to_v7(conn: &Connection) -> Result<(), AppError> {
    conn.execute_batch(
        r#"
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

        CREATE INDEX IF NOT EXISTS idx_python_projects_path
        ON python_projects(path);
        "#,
    )?;
    Ok(())
}

// 主迁移函数：按版本号顺序执行
fn apply_schema_migrations_on_conn(conn: &Connection) -> Result<(), AppError> {
    let version = Self::get_schema_version(conn)?;

    // 版本检查：从 1 开始，依次执行
    if version < 1 { Self::migrate_v1(conn)?; }
    if version < 2 { Self::migrate_v2(conn)?; }
    if version < 3 { Self::migrate_v3(conn)?; }
    if version < 4 { Self::migrate_v4(conn)?; }
    if version < 5 { Self::migrate_v5(conn)?; }
    if version < 6 { Self::migrate_v6(conn)?; }
    if version < 7 { Self::migrate_v6_to_v7(conn)?; }  // 新增

    Self::set_schema_version(conn, SCHEMA_VERSION)?;
    Ok(())
}
```

**迁移流程图**：

```
用户启动应用
     │
     ▼
┌─────────────────┐
│ 检查 user_version │
└────────┬────────┘
         │
    version < 7?
         │
    ┌────┴────┐
    │ Yes     │ No
    ▼         ▼
┌─────────┐  ┌─────────┐
│执行迁移  │  │跳过迁移  │
│v6 → v7  │  │         │
└────┬────┘  └────┬────┘
     │            │
     ▼            ▼
┌─────────────────────┐
│ 设置 user_version=7 │
└─────────────────────┘
```

### DAO 层实现详解

**文件位置**：`src-tauri/src/database/dao/pythonenv.rs`

**DAO 的职责**：封装所有数据库操作，对外提供简洁的 Rust 方法。

```rust
use crate::error::AppError;
use crate::database::Database;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============ 数据结构定义 ============

/// Python 项目实体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PythonProject {
    pub id: String,
    pub name: String,
    pub path: String,
    pub env_files: Vec<String>,
    pub field_mapping: FieldMapping,
    pub values: HashMap<String, String>,
    pub created_at: i64,
    pub updated_at: i64,
}

/// 字段映射
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FieldMapping {
    pub url: Option<String>,
    pub api_key: Option<String>,
    pub model_name: Option<String>,
}

// ============ DAO 方法实现 ============

impl Database {
    /// 获取所有项目
    ///
    /// # 返回值
    /// 按创建时间降序排列的项目列表（最新的在前）
    pub fn get_all_python_projects(&self) -> Result<Vec<PythonProject>, AppError> {
        // 1. 获取数据库连接（需要加锁，因为 Connection 不是线程安全的）
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;

        // 2. 准备 SQL 语句
        let mut stmt = conn.prepare(
            "SELECT id, name, path, env_files, field_mapping, values, created_at, updated_at
             FROM python_projects ORDER BY created_at DESC"
        )?;

        // 3. 执行查询并映射结果
        let projects = stmt.query_map([], |row| {
            // row.get(N) 获取第 N 列的值
            // JSON 字段需要手动反序列化
            Ok(PythonProject {
                id: row.get(0)?,
                name: row.get(1)?,
                path: row.get(2)?,
                // JSON 字符串 → Vec<String>
                env_files: serde_json::from_str(&row.get::<_, String>(3)?).unwrap_or_default(),
                // JSON 字符串 → FieldMapping
                field_mapping: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                // JSON 字符串 → HashMap<String, String>
                values: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })?.collect::<Result<Vec<_>, _>>()?;

        Ok(projects)
    }

    /// 根据 ID 获取单个项目
    pub fn get_python_project(&self, id: &str) -> Result<Option<PythonProject>, AppError> {
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        let mut stmt = conn.prepare(
            "SELECT id, name, path, env_files, field_mapping, values, created_at, updated_at
             FROM python_projects WHERE id = ?"
        )?;

        let mut projects = stmt.query_map([id], |row| {
            Ok(PythonProject {
                id: row.get(0)?,
                name: row.get(1)?,
                path: row.get(2)?,
                env_files: serde_json::from_str(&row.get::<_, String>(3)?).unwrap_or_default(),
                field_mapping: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                values: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })?;

        match projects.next() {
            Some(p) => Ok(Some(p?)),
            None => Ok(None),
        }
    }

    /// 根据路径检查项目是否存在
    ///
    /// 用途：防止添加重复项目
    pub fn get_python_project_by_path(&self, path: &str) -> Result<Option<PythonProject>, AppError> {
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        let mut stmt = conn.prepare(
            "SELECT id, name, path, env_files, field_mapping, values, created_at, updated_at
             FROM python_projects WHERE path = ?"
        )?;

        let mut projects = stmt.query_map([path], |row| {
            Ok(PythonProject {
                id: row.get(0)?,
                name: row.get(1)?,
                path: row.get(2)?,
                env_files: serde_json::from_str(&row.get::<_, String>(3)?).unwrap_or_default(),
                field_mapping: serde_json::from_str(&row.get::<_, String>(4)?).unwrap_or_default(),
                values: serde_json::from_str(&row.get::<_, String>(5)?).unwrap_or_default(),
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })?;

        match projects.next() {
            Some(p) => Ok(Some(p?)),
            None => Ok(None),
        }
    }

    /// 插入新项目
    pub fn insert_python_project(&self, project: &PythonProject) -> Result<(), AppError> {
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;

        // 使用 params! 宏简化参数绑定
        conn.execute(
            "INSERT INTO python_projects (id, name, path, env_files, field_mapping, values, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                project.id,
                project.name,
                project.path,
                // Rust 结构体 → JSON 字符串
                serde_json::to_string(&project.env_files).unwrap_or_else(|_| "[]".to_string()),
                serde_json::to_string(&project.field_mapping).unwrap_or_else(|_| "{}".to_string()),
                serde_json::to_string(&project.values).unwrap_or_else(|_| "{}".to_string()),
                project.created_at,
                project.updated_at,
            ],
        )?;

        Ok(())
    }

    /// 更新项目
    pub fn update_python_project(&self, project: &PythonProject) -> Result<(), AppError> {
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;

        conn.execute(
            "UPDATE python_projects
             SET name = ?1, path = ?2, env_files = ?3, field_mapping = ?4, values = ?5, updated_at = ?6
             WHERE id = ?7",
            params![
                project.name,
                project.path,
                serde_json::to_string(&project.env_files).unwrap_or_else(|_| "[]".to_string()),
                serde_json::to_string(&project.field_mapping).unwrap_or_else(|_| "{}".to_string()),
                serde_json::to_string(&project.values).unwrap_or_else(|_| "{}".to_string()),
                project.updated_at,
                project.id,  // WHERE 条件
            ],
        )?;

        Ok(())
    }

    /// 删除项目
    pub fn delete_python_project(&self, id: &str) -> Result<(), AppError> {
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        conn.execute("DELETE FROM python_projects WHERE id = ?", [id])?;
        Ok(())
    }
}
```

**关键知识点**：

1. **Mutex 锁**：`self.conn.lock()` 确保 SQLite 连接的线程安全
2. **rusqlite 的 query_map**：将查询结果映射到 Rust 结构体
3. **serde_json**：处理 JSON 序列化/反序列化
4. **Option 类型**：表示可能不存在的值，避免空指针异常

### 修改 mod.rs 导出

**文件位置**：`src-tauri/src/database/dao/mod.rs`

```rust
// 在文件末尾添加
pub mod pythonenv;

// 或者在已有的 mod 声明区域添加
```

---

## 服务层详解

### 服务层职责

命令层只负责接收请求和返回响应，**业务逻辑**放在服务层：

- 文件系统操作（扫描 .env、读写文件）
- 数据验证
- 错误处理
- 跨模块协调

### 目录结构

```
src-tauri/src/services/pythonenv/
├── mod.rs           # 模块入口，导出公共接口
└── env_manager.rs   # .env 文件管理逻辑
```

### env_manager.rs 详解

```rust
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

use crate::error::AppError;

/// 扫描项目目录下所有 .env 文件
///
/// # 参数
/// - `project_path`: 项目根目录的绝对路径
///
/// # 返回值
/// 相对于项目根目录的 .env 文件路径列表
///
/// # 示例
/// ```
/// let files = scan_env_files(Path::new("/home/user/myproject"))?;
/// // 返回: [".env", "backend/.env", "frontend/.env.local"]
/// ```
pub fn scan_env_files(project_path: &Path) -> Result<Vec<String>, AppError> {
    let mut env_files = Vec::new();

    // 递归遍历目录
    scan_env_files_recursive(project_path, project_path, &mut env_files)?;

    // 按路径排序，保证输出稳定
    env_files.sort();

    Ok(env_files)
}

/// 递归扫描辅助函数
fn scan_env_files_recursive(
    root: &Path,          // 项目根目录
    current: &Path,       // 当前遍历的目录
    env_files: &mut Vec<String>,
) -> Result<(), AppError> {
    // 读取当前目录
    let entries = fs::read_dir(current)
        .map_err(|e| AppError::Io(format!("Failed to read directory {:?}: {}", current, e)))?;

    for entry in entries {
        let entry = entry.map_err(|e| AppError::Io(e.to_string()))?;
        let path = entry.path();

        // 跳过隐藏目录（以 . 开头，但 .env 文件除外）
        let file_name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");

        if path.is_dir() {
            // 跳过 node_modules, .git, venv 等目录
            if should_skip_dir(file_name) {
                continue;
            }
            // 递归进入子目录
            scan_env_files_recursive(root, &path, env_files)?;
        } else if path.is_file() {
            // 检查是否是 .env 文件
            // 匹配: .env, .env.local, .env.development, .env.production.local
            if is_env_file(file_name) {
                // 转换为相对路径
                let relative = path.strip_prefix(root)
                    .map_err(|e| AppError::Internal(format!("Path prefix error: {}", e)))?;
                env_files.push(relative.to_string_lossy().to_string());
            }
        }
    }

    Ok(())
}

/// 判断是否应该跳过该目录
fn should_skip_dir(name: &str) -> bool {
    matches!(name,
        "node_modules" | "venv" | ".venv" | ".git" | ".svn" |
        "__pycache__" | "dist" | "build" | "target" | ".idea" | ".vscode"
    )
}

/// 判断是否是 .env 文件
///
/// 匹配模式:
/// - .env
/// - .env.local
/// - .env.development
/// - .env.production
/// - .env.development.local
/// - .env.production.local
fn is_env_file(name: &str) -> bool {
    name == ".env" || name.starts_with(".env.")
}

/// 读取 .env 文件内容
///
/// # 返回值
/// 键值对 HashMap，不包含注释和空行
pub fn read_env_file(path: &Path) -> Result<HashMap<String, String>, AppError> {
    let mut result = HashMap::new();

    // 检查文件是否存在
    if !path.exists() {
        return Ok(result);
    }

    let file = fs::File::open(path)
        .map_err(|e| AppError::Io(format!("Failed to open {:?}: {}", path, e)))?;

    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line.map_err(|e| AppError::Io(e.to_string()))?;

        // 跳过空行和注释
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        // 解析 KEY=VALUE
        if let Some((key, value)) = parse_env_line(trimmed) {
            result.insert(key, value);
        }
    }

    Ok(result)
}

/// 解析单行 .env 内容
///
/// 支持格式:
/// - KEY=value
/// - KEY="value with spaces"
/// - KEY='value with spaces'
/// - KEY=value # comment
fn parse_env_line(line: &str) -> Option<(String, String)> {
    // 找到第一个等号
    let eq_pos = line.find('=')?;
    let key = line[..eq_pos].trim().to_string();
    let mut value = line[eq_pos + 1..].trim();

    // 移除行尾注释
    if let Some(comment_pos) = value.find(" #") {
        value = &value[..comment_pos];
    }

    // 移除引号
    if (value.starts_with('"') && value.ends_with('"')) ||
       (value.starts_with('\'') && value.ends_with('\'')) {
        value = &value[1..value.len()-1];
    }

    Some((key, value.to_string()))
}

/// 写入字段到 .env 文件
///
/// 特点:
/// - 只修改指定字段，保留其他内容
/// - 不存在的字段会追加到文件末尾
/// - 保留注释和空行
///
/// # 参数
/// - `path`: .env 文件路径
/// - `fields`: 要写入的字段
pub fn write_env_fields(path: &Path, fields: &HashMap<String, String>) -> Result<(), AppError> {
    // 如果文件不存在，创建新文件
    if !path.exists() {
        // 确保父目录存在
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| AppError::Io(format!("Failed to create directory {:?}: {}", parent, e)))?;
        }

        // 写入所有字段
        let mut content = String::new();
        for (key, value) in fields {
            content.push_str(&format!("{}={}\n", key, value));
        }

        fs::write(path, content)
            .map_err(|e| AppError::Io(format!("Failed to write {:?}: {}", path, e)))?;

        return Ok(());
    }

    // 读取现有内容
    let content = fs::read_to_string(path)
        .map_err(|e| AppError::Io(format!("Failed to read {:?}: {}", path, e)))?;

    // 逐行处理
    let mut new_lines = Vec::new();
    let mut fields_to_add = fields.clone();

    for line in content.lines() {
        let trimmed = line.trim();

        // 保留空行和注释
        if trimmed.is_empty() || trimmed.starts_with('#') {
            new_lines.push(line.to_string());
            continue;
        }

        // 检查是否需要修改
        if let Some(eq_pos) = trimmed.find('=') {
            let key = trimmed[..eq_pos].trim();

            if let Some(new_value) = fields_to_add.remove(key) {
                // 替换现有行
                new_lines.push(format!("{}={}", key, new_value));
            } else {
                // 保持原样
                new_lines.push(line.to_string());
            }
        } else {
            new_lines.push(line.to_string());
        }
    }

    // 追加新字段
    for (key, value) in fields_to_add {
        new_lines.push(format!("{}={}", key, value));
    }

    // 写入文件（原子操作：先写临时文件，再重命名）
    let temp_path = path.with_extension("env.tmp");

    {
        let mut file = fs::File::create(&temp_path)
            .map_err(|e| AppError::Io(format!("Failed to create temp file: {}", e)))?;

        for line in &new_lines {
            writeln!(file, "{}", line)
                .map_err(|e| AppError::Io(format!("Failed to write: {}", e)))?;
        }
    }

    // 原子重命名
    fs::rename(&temp_path, path)
        .map_err(|e| AppError::Io(format!("Failed to rename temp file: {}", e)))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_env_line() {
        assert_eq!(parse_env_line("KEY=value"), Some(("KEY".to_string(), "value".to_string())));
        assert_eq!(parse_env_line("KEY=value # comment"), Some(("KEY".to_string(), "value".to_string())));
        assert_eq!(parse_env_line("KEY=\"value with spaces\""), Some(("KEY".to_string(), "value with spaces".to_string())));
        assert_eq!(parse_env_line("# comment"), None);
        assert_eq!(parse_env_line(""), None);
    }

    #[test]
    fn test_is_env_file() {
        assert!(is_env_file(".env"));
        assert!(is_env_file(".env.local"));
        assert!(is_env_file(".env.development"));
        assert!(is_env_file(".env.production.local"));
        assert!(!is_env_file("env"));
        assert!(!is_env_file(".environment"));
    }
}
```

### mod.rs 导出

```rust
// src-tauri/src/services/pythonenv/mod.rs

mod env_manager;

// 重新导出公共接口
pub use env_manager::*;
```

---

## 命令层详解

### 命令层职责

命令层是前端和后端的桥梁：

1. **接收前端请求**：通过 Tauri IPC
2. **参数验证**：检查参数有效性
3. **调用服务层**：执行业务逻辑
4. **错误转换**：将错误转换为前端可处理的格式

### pythonenv.rs 详解

```rust
// src-tauri/src/commands/pythonenv.rs

use std::collections::HashMap;
use std::path::PathBuf;

use tauri::State;

use crate::database::dao::pythonenv::{PythonProject, FieldMapping};
use crate::database::Database;
use crate::error::AppError;
use crate::services::pythonenv::{scan_env_files, read_env_file, write_env_fields};

/// 应用状态（包含数据库连接）
pub struct AppState {
    pub db: Database,
}

// ============ 项目 CRUD 命令 ============

/// 获取所有 Python 项目
#[tauri::command]
pub async fn list_python_projects(
    state: State<'_, AppState>,
) -> Result<Vec<PythonProject>, String> {
    state.db.get_all_python_projects()
        .map_err(|e| e.to_string())
}

/// 获取单个项目
#[tauri::command]
pub async fn get_python_project(
    state: State<'_, AppState>,
    id: String,
) -> Result<Option<PythonProject>, String> {
    state.db.get_python_project(&id)
        .map_err(|e| e.to_string())
}

/// 添加项目
///
/// 流程:
/// 1. 验证路径存在
/// 2. 扫描 .env 文件
/// 3. 保存到数据库
#[tauri::command]
pub async fn add_python_project(
    state: State<'_, AppState>,
    mut project: PythonProject,
) -> Result<(), String> {
    // 1. 验证路径
    let path = PathBuf::from(&project.path);
    if !path.exists() {
        return Err(format!("Path does not exist: {}", project.path));
    }
    if !path.is_dir() {
        return Err(format!("Path is not a directory: {}", project.path));
    }

    // 2. 检查是否已存在
    if state.db.get_python_project_by_path(&project.path)
        .map_err(|e| e.to_string())?
        .is_some()
    {
        return Err(format!("Project already exists: {}", project.path));
    }

    // 3. 扫描 .env 文件
    project.env_files = scan_env_files(&path)
        .map_err(|e| e.to_string())?;

    // 4. 设置时间戳
    let now = chrono::Utc::now().timestamp_millis();
    project.created_at = now;
    project.updated_at = now;

    // 5. 保存
    state.db.insert_python_project(&project)
        .map_err(|e| e.to_string())?;

    Ok(())
}

/// 更新项目
#[tauri::command]
pub async fn update_python_project(
    state: State<'_, AppState>,
    mut project: PythonProject,
) -> Result<(), String> {
    // 更新时间戳
    project.updated_at = chrono::Utc::now().timestamp_millis();

    state.db.update_python_project(&project)
        .map_err(|e| e.to_string())
}

/// 删除项目
#[tauri::command]
pub async fn delete_python_project(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    state.db.delete_python_project(&id)
        .map_err(|e| e.to_string())
}

// ============ .env 文件操作命令 ============

/// 扫描目录下的 .env 文件
///
/// 前端可以在添加项目前预览有哪些 .env 文件
#[tauri::command]
pub async fn scan_project_env_files(
    path: String,
) -> Result<Vec<String>, String> {
    let project_path = PathBuf::from(&path);

    if !project_path.exists() {
        return Err(format!("Path does not exist: {}", path));
    }

    scan_env_files(&project_path)
        .map_err(|e| e.to_string())
}

/// 读取单个 .env 文件内容
#[tauri::command]
pub async fn read_project_env_file(
    path: String,
) -> Result<HashMap<String, String>, String> {
    let env_path = PathBuf::from(&path);

    read_env_file(&env_path)
        .map_err(|e| e.to_string())
}

/// 同步值到选中的 .env 文件
///
/// 核心功能：将配置的值批量写入多个 .env 文件
#[tauri::command]
pub async fn sync_to_env_files(
    state: State<'_, AppState>,
    project_id: String,
    selected_files: Vec<String>,
) -> Result<(), String> {
    // 1. 获取项目信息
    let project = state.db.get_python_project(&project_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Project not found: {}", project_id))?;

    // 2. 构建要写入的字段
    let mut fields = HashMap::new();

    // 根据 field_mapping 转换
    if let Some(url_field) = &project.field_mapping.url {
        if let Some(url_value) = &project.values.get("url") {
            fields.insert(url_field.clone(), url_value.clone());
        }
    }

    if let Some(api_key_field) = &project.field_mapping.api_key {
        if let Some(api_key_value) = &project.values.get("api_key") {
            fields.insert(api_key_field.clone(), api_key_value.clone());
        }
    }

    if let Some(model_field) = &project.field_mapping.model_name {
        if let Some(model_value) = &project.values.get("model_name") {
            fields.insert(model_field.clone(), model_value.clone());
        }
    }

    // 3. 写入每个选中的文件
    let project_path = PathBuf::from(&project.path);

    for relative_path in selected_files {
        let env_path = project_path.join(&relative_path);

        write_env_fields(&env_path, &fields)
            .map_err(|e| format!("Failed to write {}: {}", relative_path, e))?;
    }

    Ok(())
}
```

### 注册命令

**文件位置**：`src-tauri/src/lib.rs`

```rust
// 在 invoke_handler 中注册新命令
.invoke_handler(tauri::generate_handler![
    // ... 已有命令
    crate::commands::pythonenv::list_python_projects,
    crate::commands::pythonenv::get_python_project,
    crate::commands::pythonenv::add_python_project,
    crate::commands::pythonenv::update_python_project,
    crate::commands::pythonenv::delete_python_project,
    crate::commands::pythonenv::scan_project_env_files,
    crate::commands::pythonenv::read_project_env_file,
    crate::commands::pythonenv::sync_to_env_files,
])
```

---

## 前端层详解

### API 封装层

**文件位置**：`src/lib/api/pythonenv.ts`

```typescript
// Tauri IPC 调用封装
import { invoke } from '@tauri-apps/api/core';
import type { PythonProject } from '../../types';

// ============ 项目 CRUD ============

export async function listPythonProjects(): Promise<PythonProject[]> {
  return invoke('list_python_projects');
}

export async function getPythonProject(id: string): Promise<PythonProject | null> {
  return invoke('get_python_project', { id });
}

export async function addPythonProject(project: Omit<PythonProject, 'id' | 'createdAt' | 'updatedAt'>): Promise<void> {
  return invoke('add_python_project', { project });
}

export async function updatePythonProject(project: PythonProject): Promise<void> {
  return invoke('update_python_project', { project });
}

export async function deletePythonProject(id: string): Promise<void> {
  return invoke('delete_python_project', { id });
}

// ============ .env 文件操作 ============

export async function scanProjectEnvFiles(path: string): Promise<string[]> {
  return invoke('scan_project_env_files', { path });
}

export async function readProjectEnvFile(path: string): Promise<Record<string, string>> {
  return invoke('read_project_env_file', { path });
}

export async function syncToEnvFiles(projectId: string, selectedFiles: string[]): Promise<void> {
  return invoke('sync_to_env_files', { projectId, selectedFiles });
}
```

### 类型定义

**文件位置**：`src/types.ts`

```typescript
// 添加到 types.ts 文件中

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

### 组件设计

```
src/components/pythonenv/
├── PythonProjectList.tsx      # 主视图：项目列表
├── PythonProjectCard.tsx      # 单个项目卡片
├── PythonProjectForm.tsx      # 添加/编辑表单
├── EnvFileSelector.tsx        # .env 文件多选
├── FieldMappingForm.tsx       # 字段映射表单
└── index.ts                   # 导出
```

### 数据流图

```
┌─────────────────────────────────────────────────────────────────┐
│                         用户界面                                 │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  PythonProjectList                                              │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │  [添加项目]                                              │   │
│  │                                                         │   │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐    │   │
│  │  │ ProjectCard │  │ ProjectCard │  │ ProjectCard │    │   │
│  │  │   编辑      │  │   编辑      │  │   编辑      │    │   │
│  │  │   删除      │  │   删除      │  │   删除      │    │   │
│  │  │   同步      │  │   同步      │  │   同步      │    │   │
│  │  └─────────────┘  └─────────────┘  └─────────────┘    │   │
│  └─────────────────────────────────────────────────────────┘   │
│                                                                 │
│  PythonProjectForm (对话框)                                     │
│  ┌─────────────────────────────────────────────────────────┐   │
│  │  项目名称: [__________]                                  │   │
│  │  项目路径: [__________] [选择目录]                        │   │
│  │                                                         │   │
│  │  扫描到的 .env 文件:                                     │   │
│  │  ┌───────────────────────────────────────────────┐     │   │
│  │  │ ☑ .env                                         │     │   │
│  │  │ ☑ backend/.env                                 │     │   │
│  │  │ ☐ frontend/.env.local                          │     │   │
│  │  └───────────────────────────────────────────────┘     │   │
│  │                                                         │   │
│  │  字段映射:                                               │   │
│  │  URL 字段名:    [OPENAI_BASE_URL______]                │   │
│  │  API Key 字段名: [OPENAI_API_KEY______]                │   │
│  │  Model 字段名:  [MODEL_NAME__________]                 │   │
│  │                                                         │   │
│  │  要写入的值:                                             │   │
│  │  URL:    [https://api.example.com______]               │   │
│  │  API Key: [sk-xxxxxxxxxxxxxxxx________]                │   │
│  │  Model:  [gpt-4______________________]                 │   │
│  │                                                         │   │
│  │                    [取消]  [保存]                       │   │
│  └─────────────────────────────────────────────────────────┘   │
│                                                                 │
└─────────────────────────────────────────────────────────────────┘
```

---

## 完整数据流

### 添加项目流程

```
用户点击「添加项目」
         │
         ▼
┌─────────────────────────┐
│  打开目录选择对话框       │
│  (Tauri dialog API)     │
└───────────┬─────────────┘
            │
            ▼
┌─────────────────────────┐
│  前端调用               │
│  scanProjectEnvFiles()  │
└───────────┬─────────────┘
            │ Tauri IPC
            ▼
┌─────────────────────────┐
│  后端命令               │
│  scan_project_env_files │
└───────────┬─────────────┘
            │
            ▼
┌─────────────────────────┐
│  服务层               │
│  scan_env_files()       │
│  递归扫描目录            │
└───────────┬─────────────┘
            │
            ▼
┌─────────────────────────┐
│  返回 .env 文件列表      │
│  [".env", "backend/.env"]│
└───────────┬─────────────┘
            │
            ▼
┌─────────────────────────┐
│  用户填写表单            │
│  - 名称                 │
│  - 字段映射             │
│  - 值                   │
└───────────┬─────────────┘
            │
            ▼
┌─────────────────────────┐
│  前端调用               │
│  addPythonProject()     │
└───────────┬─────────────┘
            │ Tauri IPC
            ▼
┌─────────────────────────┐
│  后端命令               │
│  add_python_project     │
└───────────┬─────────────┘
            │
            ▼
┌─────────────────────────┐
│  DAO 层                 │
│  insert_python_project  │
└───────────┬─────────────┘
            │
            ▼
┌─────────────────────────┐
│  SQLite                 │
│  INSERT INTO ...        │
└─────────────────────────┘
```

### 同步到 .env 文件流程

```
用户点击「同步」
         │
         ▼
┌─────────────────────────────┐
│  前端获取选中的 .env 文件    │
│  [".env", "backend/.env"]   │
└───────────┬─────────────────┘
            │
            ▼
┌─────────────────────────────┐
│  前端调用                   │
│  syncToEnvFiles(            │
│    projectId,               │
│    selectedFiles            │
│  )                          │
└───────────┬─────────────────┘
            │ Tauri IPC
            ▼
┌─────────────────────────────┐
│  后端命令                   │
│  sync_to_env_files          │
└───────────┬─────────────────┘
            │
            ▼
┌─────────────────────────────┐
│  1. 获取项目信息             │
│     DAO: get_python_project │
└───────────┬─────────────────┘
            │
            ▼
┌─────────────────────────────┐
│  2. 构建字段映射             │
│     field_mapping + values  │
│     → {"OPENAI_API_KEY":    │
│        "sk-xxx"}            │
└───────────┬─────────────────┘
            │
            ▼
┌─────────────────────────────┐
│  3. 遍历选中的文件           │
│     for file in files:      │
└───────────┬─────────────────┘
            │
            ▼
┌─────────────────────────────┐
│  4. 写入每个文件             │
│     write_env_fields()      │
│     - 读取现有内容           │
│     - 替换目标字段           │
│     - 追加新字段             │
│     - 保留注释和空行         │
└───────────┬─────────────────┘
            │
            ▼
┌─────────────────────────────┐
│  返回成功                   │
└─────────────────────────────┘
```

---

## 常见问题与解决方案

### Q1: 为什么用 SQLite 而不是 JSON 文件？

| 对比项 | SQLite | JSON 文件 |
|--------|--------|-----------|
| 查询性能 | 快（索引） | 慢（全量加载） |
| 并发安全 | 内置锁 | 需自己实现 |
| 数据完整性 | 事务支持 | 可能损坏 |
| 复杂查询 | SQL 强大 | 需手动实现 |

**本项目已有 SQLite 基础设施**，直接复用最简单。

### Q2: 为什么 DAO 层用 Mutex？

SQLite 的 `Connection` 不是线程安全的，Rust 编译器会阻止跨线程共享。解决方案：

```rust
pub struct Database {
    conn: Arc<Mutex<Connection>>,  // Arc: 多线程共享, Mutex: 互斥访问
}
```

### Q3: 如何处理 .env 文件格式多样性？

不同项目的 .env 格式可能不同：

```env
# 格式 1: 无引号
API_KEY=sk-xxx

# 格式 2: 双引号
API_KEY="sk-xxx"

# 格式 3: 单引号
API_KEY='sk-xxx'

# 格式 4: 带注释
API_KEY=sk-xxx # production key

# 格式 5: 多行值
PRIVATE_KEY="-----BEGIN RSA PRIVATE KEY-----
MIIEpAIBAAKCAQ...
-----END RSA PRIVATE KEY-----"
```

**解决方案**：
- 读取时解析所有格式
- 写入时使用统一格式（无引号，除非值包含空格）
- 多行值用双引号包裹

### Q4: 如何避免误删其他配置？

写入策略：
1. 逐行读取原文件
2. 只修改匹配的字段
3. 保留注释和空行
4. 新字段追加到末尾

```rust
// 伪代码
for line in original_lines {
    if line.starts_with(target_key) {
        // 替换
        new_lines.push(format!("{}={}", key, new_value));
    } else {
        // 保持原样
        new_lines.push(line);
    }
}
// 追加新字段
for (key, value) in new_fields {
    new_lines.push(format!("{}={}", key, value));
}
```

### Q5: 如何处理跨平台路径？

Windows 和 Unix 路径格式不同：

```rust
use std::path::PathBuf;

// 正确：使用 PathBuf，自动处理分隔符
let path = PathBuf::from("C:\\Users\\project").join(".env");
// 或
let path = PathBuf::from("/home/user/project").join(".env");

// 错误：字符串拼接
let path = "C:\\Users\\project" + "\\" + ".env";  // Windows 特定
```

**本项目策略**：
- 存储相对路径，避免绝对路径问题
- 使用 `strip_prefix` 转换为相对路径
- 使用 `join` 拼接路径

---

## 文件修改清单汇总

### 新建文件

| 文件路径 | 功能 |
|----------|------|
| `src-tauri/src/database/dao/pythonenv.rs` | DAO 层实现 |
| `src-tauri/src/services/pythonenv/mod.rs` | 服务模块入口 |
| `src-tauri/src/services/pythonenv/env_manager.rs` | .env 文件操作 |
| `src-tauri/src/commands/pythonenv.rs` | Tauri 命令 |
| `src/lib/api/pythonenv.ts` | 前端 API 封装 |
| `src/components/pythonenv/index.ts` | 组件导出 |
| `src/components/pythonenv/PythonProjectList.tsx` | 项目列表 |
| `src/components/pythonenv/PythonProjectCard.tsx` | 项目卡片 |
| `src/components/pythonenv/PythonProjectForm.tsx` | 添加/编辑表单 |
| `src/components/pythonenv/EnvFileSelector.tsx` | .env 文件选择器 |
| `src/components/pythonenv/FieldMappingForm.tsx` | 字段映射表单 |

### 修改文件

| 文件路径 | 改动内容 |
|----------|----------|
| `src-tauri/src/database/schema.rs` | 添加 v6→v7 迁移 |
| `src-tauri/src/database/dao/mod.rs` | 添加 `pub mod pythonenv;` |
| `src-tauri/src/services/mod.rs` | 添加 `pub mod pythonenv;` |
| `src-tauri/src/commands/mod.rs` | 添加 `pub mod pythonenv;` |
| `src-tauri/src/lib.rs` | 注册新命令到 `invoke_handler` |
| `src/types.ts` | 添加 `PythonProject` 类型 |
| `src/App.tsx` | 添加 PythonEnv 路由 |
| `src/components/AppSwitcher.tsx` | 添加 PythonEnv 入口图标 |
| `src/locales/en/translation.json` | 添加英文翻译 |
| `src/locales/zh/translation.json` | 添加中文翻译 |
| `src/locales/ja/translation.json` | 添加日文翻译 |

---

## 验证清单

- [ ] `cargo clippy` 通过（后端代码检查）
- [ ] `cargo test` 通过（后端单元测试）
- [ ] `pnpm typecheck` 通过（前端类型检查）
- [ ] `pnpm test:unit` 通过（前端单元测试）
- [ ] 数据库迁移成功：启动后检查 `user_version = 7`
- [ ] 添加项目：选择目录后正确扫描 .env 文件
- [ ] 配置字段映射：保存后重新打开数据正确
- [ ] 同步功能：选中的 .env 文件正确更新
- [ ] 安全性：同步后其他配置未被修改
- [ ] 删除项目：数据库记录正确删除
- [ ] 国际化：三种语言正确显示

---

## 延伸阅读

- [Tauri Commands 文档](https://tauri.app/v2/guides/features/command/)
- [rusqlite 使用指南](https://docs.rs/rusqlite/)
- [Serde JSON 文档](https://docs.rs/serde_json/)
- [.env 文件格式规范](https://dotenvx.com/docs/env-file)
