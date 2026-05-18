# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-05-18

### Added

- **模块 E（安全防护）**：新增 `privacy_audit`、`firewall`、`security_events`、`file_vault` 四个工具
  - `privacy_audit`：隐私审计，检查应用隐私权限
  - `firewall`：防火墙状态检查
  - `security_events`：安全事件查看（登录、sudo、失败登录）
  - `file_vault`：文件保险箱，对文件/文件夹加密压缩
- **模块 D（性能优化）**：新增 `mem_clean`、`disk_analyze`、`startup` 三个工具
  - `mem_clean`：释放内存缓存，列出内存占用最大的进程
  - `disk_analyze`：分析磁盘使用情况，列出大文件和缓存目录
  - `startup`：管理 macOS 登录项，提升开机速度
- **模块 F（工具生态）**：新增 `brew`、`dev_env`、`cli_tools` 三个工具
  - `brew`：完整的 Homebrew 管理（搜索/安装/更新/清理）
  - `dev_env`：一键配置 Node/Python/Go/Rust 等开发环境
  - `cli_tools`：快速安装常用 CLI 工具（jq、fd、ripgrep、fzf 等）
- **JSON 输出增强**：支持工具 metadata 传递，便于程序化处理
- **历史记录增强**：新增 `query_by_tool`、`export_json`、`clear`、`stats` 命令

### Changed

- Agent Loop 架构优化，工具调度更高效
- 错误处理更友好，中文提示更清晰

---

## [0.1.0] - 2026-05-17

### Added

- **初始版本发布**
- **核心架构**：Agent Loop 架构，LLM 意图理解 + 工具执行
- **LLM 双后端**：OpenAI Function Calling + Claude Tool Use
- **六大模块（部分）**：
  - 模块 A（系统使用）：App 管理、文件操作
  - 模块 B（系统管理）：进程管理、权限检测
  - 模块 C（故障排查）：日志分析、智能诊断、修复建议
- **安全特性**：
  - Shell 命令注入防护（参数化调用）
  - 危险路径保护（/、/System 等目录拒绝删除）
  - 操作二次确认机制
  - 完整审计日志（history.jsonl）
- **命令行接口**：交互式对话、单次命令、JSON 输出、子命令（init/doctor/config/history）
- **文档**：设计系统（DESIGN.md）、产品需求（PRD.md）、系统架构（docs/system_design.md）
- **落地页原型**：Warp × Linear 风格暗色主题页面（index.html）

---

## [Unreleased]

### Planned

- Homebrew Formula 提交到 core/tap
- 插件机制
- 本地模型支持（Ollama）
- 自更新机制
