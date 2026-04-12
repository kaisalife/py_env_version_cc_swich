# PythonEnv 新模块实现计划

## Context

用户需要将原来的"导出 Provider 配置到 .env 文件"功能重构为一个独立的应用模块 `PythonEnv`，作为新的 `AppType` 存在，与 Claude、Codex、Gemini 等模块平级。

**核心差异**：
- 现有 AppType：每个管理一个 CLI 工具的单一配置文件
- PythonEnv：管理**多个** Python 项目，每个项目有自己的 `.env` 文件

**设计决策**：
1. Python 项目存储为 `Provider` 记录（`app_type = "pythonenv"`）
2. 使用 **additive mode**（类似 OpenCode/OpenClaw），无单一切换概念
3. 不需要 MCP 和 Proxy 支持（非 AI CLI 工具）

---

## Implementation

### Phase 1: 后端核心 - AppType 扩展

**文件**: `src-tauri/src/app_config.rs`

1. AppType 枚举添加 `PythonEnv` 变体（约 line 295）
2. `as_str()` 添加 `"pythonenv"` 分支（约 line 305）
3. `is_additive_mode()` 添加 `AppType::PythonEnv`（约 line 318）
4. `all()` 迭代器添加新变体（约 line 325）
5. `FromStr` 添加解析分支（约 line 342）

```rust
pub enum AppType {
    Claude,
    Codex,
    Gemini,
    OpenCode,
    OpenClaw,
    PythonEnv,  // NEW
}

impl AppType {
    pub fn is_additive_mode(&self) -> bool {
        matches!(self, AppType::OpenCode | AppType::OpenClaw | AppType::PythonEnv)
    }
}
```

**文件**: `src-tauri/src/app_config.rs` (McpApps/SkillApps)

1. `McpApps` 添加 `pub pythonenv: bool` 字段（约 line 17）
2. `SkillApps` 添加 `pub pythonenv: bool` 字段（约 line 77）
3. 更新 `is_enabled_for()`, `set_enabled_for()`, `enabled_apps()`, `is_empty()` 方法

**文件**: `src-tauri/src/app_config.rs` (CommonConfigSnippets/PromptRoot/McpRoot)

1. `CommonConfigSnippets` 添加 `pub pythonenv: Option<String>` 字段
2. `PromptRoot` 添加 `pub pythonenv: PromptConfig` 字段
3. `McpRoot` 添加 `pub pythonenv: McpConfig` 字段
4. 更新对应的 `get()`, `set()` 方法

---

### Phase 2: 数据库迁移

**文件**: `src-tauri/src/database/schema.rs`

1. 更新 `SCHEMA_VERSION` 从 6 到 7（约 line 5）
2. 添加迁移函数 `migrate_v6_to_v7()`:

```rust
fn migrate_v6_to_v7(conn: &Connection) -> Result<(), AppError> {
    // mcp_servers 表添加 enabled_pythonenv 列
    Self::add_column_if_missing(
        conn,
        "mcp_servers",
        "enabled_pythonenv",
        "BOOLEAN NOT NULL DEFAULT 0",
    )?;
    
    // skills 表添加 enabled_pythonenv 列
    Self::add_column_if_missing(
        conn,
        "skills",
        "enabled_pythonenv",
        "BOOLEAN NOT NULL DEFAULT 0",
    )?;
    
    Ok(())
}
```

3. 在 `apply_schema_migrations_on_conn()` 添加 v6->v7 分支（约 line 396）

**注意**: `proxy_config` 表的 CHECK 约束不需要修改，PythonEnv 不使用代理功能。

---

### Phase 3: Python 项目服务模块

**新建文件**: `src-tauri/src/services/pythonenv/mod.rs`

```rust
mod env_manager;

use crate::app_config::AppType;
use crate::error::AppError;
use crate::provider::Provider;
use crate::services::provider::ProviderService;
use crate::store::AppState;
use indexmap::IndexMap;

pub struct PythonEnvService;

impl PythonEnvService {
    pub fn list(state: &AppState) -> Result<IndexMap<String, Provider>, AppError> {
        ProviderService::list(state, AppType::PythonEnv)
    }
    
    pub fn add(state: &AppState, project: Provider) -> Result<bool, AppError> {
        ProviderService::add(state, AppType::PythonEnv, project, false)
    }
    
    pub fn update(state: &AppState, original_id: Option<&str>, project: Provider) -> Result<bool, AppError> {
        ProviderService::update(state, AppType::PythonEnv, original_id, project)
    }
    
    pub fn delete(state: &AppState, id: &str) -> Result<(), AppError> {
        ProviderService::delete(state, AppType::PythonEnv, id)
    }
    
    pub fn read_env_file(project: &Provider) -> Result<String, AppError> {
        env_manager::read_env_file(project)
    }
    
    pub fn write_env_file(project: &Provider, content: &str) -> Result<(), AppError> {
        env_manager::write_env_file(project, content)
    }
}
```

**新建文件**: `src-tauri/src/services/pythonenv/env_manager.rs`

```rust
// .env 文件读写逻辑
// 复用 gemini_config.rs 中的 parse_env_file(), serialize_env_file() 模式

pub fn read_env_file(project: &Provider) -> Result<String, AppError>
pub fn write_env_file(project: &Provider, content: &str) -> Result<(), AppError>
pub fn parse_env_content(content: &str) -> HashMap<String, String>
pub fn serialize_env_content(vars: &HashMap<String, String>) -> String
```

**修改文件**: `src-tauri/src/services/mod.rs`

```rust
pub mod pythonenv;
pub use pythonenv::PythonEnvService;
```

---

### Phase 4: Tauri 命令

**新建文件**: `src-tauri/src/commands/pythonenv.rs`

```rust
#[tauri::command]
pub async fn list_python_projects(state: State<'_, AppState>) -> Result<IndexMap<String, Provider>, String>

#[tauri::command]
pub async fn add_python_project(state: State<'_, AppState>, project: Provider) -> Result<bool, String>

#[tauri::command]
pub async fn update_python_project(state: State<'_, AppState>, original_id: Option<String>, project: Provider) -> Result<bool, String>

#[tauri::command]
pub async fn delete_python_project(state: State<'_, AppState>, id: String) -> Result<(), String>

#[tauri::command]
pub async fn read_project_env_file(project: Provider) -> Result<String, String>

#[tauri::command]
pub async fn write_project_env_file(project: Provider, content: String) -> Result<(), String>
```

**修改文件**: `src-tauri/src/commands/mod.rs`

```rust
pub mod pythonenv;
```

**修改文件**: `src-tauri/src/lib.rs`

在 `invoke_handler()` 中注册新命令。

---

### Phase 5: 前端类型和 API

**修改文件**: `src/types.ts`

```typescript
export interface VisibleApps {
  claude: boolean;
  codex: boolean;
  gemini: boolean;
  opencode: boolean;
  openclaw: boolean;
  pythonenv: boolean;  // NEW
}

// Python 项目配置结构
export interface PythonProjectConfig {
  projectPath: string;
  envFilePath?: string;  // 默认 ".env"
  pythonPath?: string;   // 默认 "python"
  venvPath?: string;     // 默认 ".venv"
}
```

**新建文件**: `src/lib/api/pythonenv.ts`

```typescript
export async function listPythonProjects(): Promise<Record<string, Provider>>
export async function addPythonProject(project: Provider): Promise<boolean>
export async function updatePythonProject(originalId: string | null, project: Provider): Promise<boolean>
export async function deletePythonProject(id: string): Promise<void>
export async function readProjectEnvFile(project: Provider): Promise<string>
export async function writeProjectEnvFile(project: Provider, content: string): Promise<void>
```

---

### Phase 6: 前端组件

**新建目录**: `src/components/pythonenv/`

| 文件 | 功能 |
|------|------|
| `PythonProjectList.tsx` | 项目列表主视图 |
| `PythonProjectCard.tsx` | 单个项目卡片 |
| `PythonProjectForm.tsx` | 添加/编辑项目表单 |
| `EnvFileEditor.tsx` | .env 文件编辑器 |

**修改文件**: `src/components/AppSwitcher.tsx`

添加 PythonEnv 到应用切换器。

**修改文件**: `src/components/settings/AppVisibilitySettings.tsx`

添加 PythonEnv 可见性开关。

**修改文件**: `src/App.tsx`

添加 PythonEnv 页面路由。

---

## 关键文件清单

### 需要新建
- `src-tauri/src/services/pythonenv/mod.rs`
- `src-tauri/src/services/pythonenv/env_manager.rs`
- `src-tauri/src/commands/pythonenv.rs`
- `src/lib/api/pythonenv.ts`
- `src/components/pythonenv/PythonProjectList.tsx`
- `src/components/pythonenv/PythonProjectCard.tsx`
- `src/components/pythonenv/PythonProjectForm.tsx`
- `src/components/pythonenv/EnvFileEditor.tsx`

### 需要修改
- `src-tauri/src/app_config.rs` - AppType, McpApps, SkillApps, CommonConfigSnippets
- `src-tauri/src/database/schema.rs` - 版本迁移
- `src-tauri/src/services/mod.rs` - 模块导出
- `src-tauri/src/commands/mod.rs` - 命令模块
- `src-tauri/src/lib.rs` - 命令注册
- `src/types.ts` - 前端类型
- `src/components/AppSwitcher.tsx` - 应用切换器
- `src/components/settings/AppVisibilitySettings.tsx` - 可见性设置
- `src/App.tsx` - 路由

### 可复用代码
- `gemini_config.rs` 的 `.env` 解析模式
- `ProviderService` 的 CRUD 模式
- `ProviderList.tsx` 的列表组件模式

---

## Verification

1. **编译检查**: `cargo clippy` 和 `pnpm typecheck` 通过
2. **数据库迁移**: 启动应用后检查 `user_version = 7`
3. **功能测试**:
   - 添加 Python 项目（选择目录）
   - 编辑项目信息
   - 读取/写入 .env 文件
   - 删除项目
4. **UI 测试**: AppSwitcher 显示 PythonEnv 图标，点击进入项目列表页
