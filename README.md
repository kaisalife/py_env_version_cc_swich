<div align="center">

# CC Switch + Python Env Manager

### CC Switch 扩展版 - 新增 Python 项目 .env 配置管理功能

[![Version](https://img.shields.io/github/v/release/farion1231/cc-switch?color=blue&label=version)](https://github.com/farion1231/cc-switch/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey.svg)](https://github.com/farion1231/cc-switch/releases)
[![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%202-orange.svg)](https://tauri.app/)

English | [中文](README_ZH.md) | [日本語](README_JA.md) | [Changelog](CHANGELOG.md)

</div>

## 关于本项目

这是 [CC Switch](https://github.com/farion1231/cc-switch) 的功能扩展版本，在原有功能基础上新增了 **Python 项目 .env 文件配置管理** 功能。

### 新增功能：Python Env Manager

一站式管理 Python 项目的环境变量配置：

- **自动扫描** - 递归扫描项目目录下的所有 `.env` 文件（支持 `.env.local`, `.env.production` 等）
- **可视化编辑** - 图形界面直接编辑环境变量，无需手动修改文件
- **多项目支持** - 管理多个 Python 项目的配置，快速切换
- **API 配置快捷写入** - 一键写入 `url`、`api_key`、`model_name` 等常用配置
- **智能引号处理** - 自动为值添加双引号，确保 Python dotenv 正确解析
- **配置模板** - 内置常用 API 配置模板，快速初始化新项目

## 原有功能（来自 CC Switch）

CC Switch 是一个跨平台桌面应用，统一管理 Claude Code、Codex、Gemini CLI、OpenCode 和 OpenClaw 五款 AI 编程工具的配置。

### 核心功能

- **统一供应商管理** - 50+ 内置预设，一键导入切换 API 供应商
- **MCP/Prompts/Skills 管理** - 跨应用的 MCP 服务器、提示词、技能包统一管理
- **本地代理与故障转移** - 热切换、格式转换、自动故障转移、健康监控
- **用量统计** - 消费追踪、请求日志、趋势图表
- **会话管理器** - 浏览、搜索、恢复对话历史
- **云同步** - 支持 Dropbox、OneDrive、iCloud、WebDAV

## 快速开始

### 安装

从 [Releases](../../releases) 页面下载对应平台的安装包：

- **Windows**: `.msi` 安装包或便携版
- **macOS**: `.dmg` 安装包（已签名公证）
- **Linux**: `.deb` / `.rpm` / `.AppImage`

### 基本使用

1. **添加供应商** - 点击"添加供应商" → 选择预设或自定义配置
2. **切换供应商** - 主界面点击"启用"或从系统托盘快速切换
3. **Python Env 管理** - 点击左侧菜单 "Python Env" → 添加项目路径 → 管理环境变量

## 开发

```bash
# 安装依赖
pnpm install

# 开发模式
pnpm dev

# 构建
pnpm build

# 类型检查
pnpm typecheck

# 运行测试
pnpm test:unit
```

### Rust 后端

```bash
cd src-tauri
cargo fmt          # 格式化
cargo clippy       # Lint 检查
cargo test         # 运行测试
```

## 技术栈

**前端**: React 18 · TypeScript · Vite · TailwindCSS · TanStack Query · shadcn/ui

**后端**: Tauri 2 · Rust · SQLite · Tokio

## 致谢

本项目基于 [farion1231/cc-switch](https://github.com/farion1231/cc-switch) 开发，感谢原作者的贡献。

## License

MIT
