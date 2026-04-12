# PythonEnv 模块实现总结

> 完成日期: 2026-04-10  
> 版本: v3.12.3

---

## 一、完成状态

### ✅ 后端 (Rust)

| 组件 | 文件 | 状态 |
|------|------|------|
| DAO 层 | `src-tauri/src/database/dao/pythonenv.rs` | ✅ 完成 |
| 服务层 | `src-tauri/src/services/pythonenv/env_manager.rs` | ✅ 完成 |
| 命令层 | `src-tauri/src/commands/pythonenv.rs` | ✅ 完成 |
| Schema 迁移 | `src-tauri/src/database/schema.rs` | ✅ 完成 (v6→v7) |
| 类型导出 | `src-tauri/src/database/mod.rs` | ✅ 完成 |

**编译验证**: `cargo check` 通过

### ✅ 前端 (React/TypeScript)

| 组件 | 文件 | 状态 |
|------|------|------|
| 类型定义 | `src/types.ts` | ✅ 完成 |
| API 封装 | `src/lib/api/pythonenv.ts` | ✅ 完成 |
| 列表组件 | `src/components/pythonenv/PythonProjectList.tsx` | ✅ 完成 |
| 卡片组件 | `src/components/pythonenv/PythonProjectCard.tsx` | ✅ 完成 |
| 表单组件 | `src/components/pythonenv/PythonProjectForm.tsx` | ✅ 完成 |
| 路由集成 | `src/App.tsx` | ✅ 完成 |
| 国际化 | `src/i18n/locales/{zh,en}.json` | ✅ 完成 |

---

## 二、核心功能

1. **项目管理**: 添加、编辑、删除 Python 项目
2. **自动扫描**: 递归扫描项目目录下的 `.env` 文件
3. **字段映射**: 将统一的 URL/API Key/Model 映射到实际字段名
4. **批量同步**: 一键将配置写入多个 `.env` 文件
5. **安全写入**: 只修改目标字段，保留注释和空行

---

## 三、Release 打包教程

### 3.1 环境准备

```bash
# 确保已安装以下工具
node -v      # Node.js 18+
rustc -v     # Rust 1.85+
pnpm -v      # pnpm 包管理器
```

### 3.2 安装依赖

```bash
cd D:\myLangchain\py-api-swicher

# 安装前端依赖
pnpm install

# 检查 Rust 编译
cd src-tauri
cargo check
```

### 3.3 执行打包

```bash
# 回到项目根目录
cd D:\myLangchain\py-api-swicher

# 执行完整打包（前端 + 后端）
pnpm build
```

**打包流程**:

```
pnpm build
    │
    ├─► pnpm run build:renderer (Vite 构建)
    │       └─► dist/ 目录
    │
    ├─► cargo build --release
    │       └─► target/release/cc-switch.exe
    │
    └─► tauri bundler
            │
            ├─► NSIS 安装包
            ├─► MSI 安装包
            └─► latest.json (更新元数据)
```

### 3.4 输出位置

打包完成后，文件位于：

```
src-tauri/target/release/
├── cc-switch.exe              # 可执行文件
└── bundle/
    ├── msi/
    │   └── CC-Switch_3.12.3_x64.msi    # MSI 安装包
    └── nsis/
        └── CC-Switch_3.12.3_x64-setup.exe  # NSIS 安装包
```

### 3.5 配置说明

**tauri.conf.json 关键配置**:

```json
{
  "productName": "CC Switch",
  "version": "3.12.3",
  "identifier": "com.ccswitch.desktop",
  "bundle": {
    "active": true,
    "targets": "all",           // 生成所有格式
    "createUpdaterArtifacts": true,  // 生成更新文件
    "windows": {
      "wix": {
        "template": "wix/per-user-main.wxs"
      }
    }
  }
}
```

### 3.6 仅打包特定格式

```bash
# 仅生成 NSIS 安装包
pnpm tauri build --bundles nsis

# 仅生成 MSI
pnpm tauri build --bundles msi

# 仅生成可执行文件（不打包）
pnpm tauri build --no-bundle
```

### 3.7 更新版本号

修改以下文件中的版本号：

| 文件 | 字段 |
|------|------|
| `package.json` | `"version": "3.12.4"` |
| `src-tauri/Cargo.toml` | `version = "3.12.4"` |
| `src-tauri/tauri.conf.json` | `"version": "3.12.4"` |

### 3.8 发布到 GitHub

```bash
# 创建 Git 标签
git tag v3.12.3
git push origin v3.12.3

# 或使用 GitHub CLI
gh release create v3.12.3 \
  ./src-tauri/target/release/bundle/msi/*.msi \
  ./src-tauri/target/release/bundle/nsis/*.exe
```

### 3.9 常见问题

**问题: 编译慢**
```bash
# 使用更多 CPU 核心
CARGO_BUILD_JOBS=8 pnpm build
```

**问题: 找不到 pnpm**
```bash
# 全局安装 pnpm
npm install -g pnpm
```

**问题: Windows Defender 误报**
- 正常现象，需要申请代码签名证书
- 或在 VirusTotal 提交白名单

---

## 四、文件修改清单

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

### 修改文件

| 文件路径 | 改动内容 |
|----------|----------|
| `src-tauri/src/database/mod.rs` | 导出类型，SCHEMA_VERSION = 7 |
| `src-tauri/src/database/dao/mod.rs` | 添加 `pub mod pythonenv;` |
| `src-tauri/src/database/schema.rs` | 添加 v6→v7 迁移函数 |
| `src-tauri/src/services/mod.rs` | 添加 `pub mod pythonenv;` |
| `src-tauri/src/commands/mod.rs` | 添加 `pub mod pythonenv;` |
| `src/types.ts` | 添加 `PythonProject`, `FieldMapping` 类型 |
| `src/App.tsx` | 添加 PythonEnv 路由 |
| `src/i18n/locales/zh.json` | 添加中文翻译 |
| `src/i18n/locales/en.json` | 添加英文翻译 |

---

## 五、后续优化建议

1. **文件监听**: 监听 `.env` 文件变化，自动更新数据库
2. **模板功能**: 支持保存常用配置为模板
3. **批量操作**: 支持多项目批量同步
4. **历史记录**: 记录同步历史，支持回滚
5. **环境切换**: 支持多套环境配置快速切换

---

## 六、参考文档

- [实现计划 (详细教学版)](./twinkly-painting-naur.md)
- [实现报告](./7_PYTHON_ENV.md)
- [Tauri Commands 文档](https://tauri.app/v2/guides/features/command/)
- [rusqlite 使用指南](https://docs.rs/rusqlite/)
