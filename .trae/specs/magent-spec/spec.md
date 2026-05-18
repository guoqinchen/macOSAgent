# magent 项目完整规格说明书

## Why

magent 是一个通过自然语言对话来操作和管理 macOS 系统的命令行智能体工具。当前项目已有完整的代码实现，但缺乏系统化的需求规格文档。本规格说明书旨在：

1. 为开发团队提供清晰的功能需求基线
2. 定义验收标准，确保功能完整性
3. 指导后续开发和迭代
4. 便于新成员快速理解项目

## What Changes

本文档为新建规格说明书，完整定义 magent 项目的功能需求、技术规格和验收标准。

**BREAKING** 本规格说明书不涉及现有代码的破坏性变更，仅作为项目文档化规范。

## Impact

- **受影响的规格**：
  - CLI 命令接口
  - LLM 集成（OpenAI/Claude）
  - 六大功能模块（系统使用/系统管理/故障排查/性能优化/安全防护/工具生态）
  - 配置管理
  - 操作历史与审计

- **受影响的代码**：
  - `magent/src/cli.rs` — CLI 参数解析
  - `magent/src/config.rs` — 配置管理
  - `magent/src/agent/` — Agent 核心逻辑
  - `magent/src/llm/` — LLM 集成
  - `magent/src/tools/` — 工具系统
  - `magent/src/modules/` — 业务模块

---

## ADDED Requirements

### Requirement: CLI 命令接口

系统 SHALL 提供命令行接口，支持以下使用模式：

#### Scenario: 单次查询模式
- **WHEN** 用户执行 `magent "检查系统健康状况"`
- **THEN** 系统解析查询内容，调用 Agent 执行，返回格式化结果

#### Scenario: 交互式模式
- **WHEN** 用户执行 `magent` 不带查询参数
- **THEN** 系统显示使用提示

#### Scenario: JSON 输出模式
- **WHEN** 用户执行 `magent "查询" --json`
- **THEN** 系统返回 JSON 格式结果，便于脚本集成

#### Scenario: 自动确认模式
- **WHEN** 用户执行 `magent "危险操作" --yes`
- **THEN** 系统跳过确认步骤，直接执行危险操作

### Requirement: 子命令支持

系统 SHALL 提供以下子命令：

#### Scenario: 初始化配置
- **WHEN** 用户执行 `magent init`
- **THEN** 系统进入交互式配置流程，引导用户选择 LLM 提供商并输入 API Key

#### Scenario: 环境诊断
- **WHEN** 用户执行 `magent doctor`
- **THEN** 系统检查 Rust 版本、macOS 版本、架构、API Key、配置文件、Homebrew、权限等

#### Scenario: 配置查看
- **WHEN** 用户执行 `magent config --list`
- **THEN** 系统以 TOML 格式显示完整配置

#### Scenario: 历史记录查看
- **WHEN** 用户执行 `magent history --limit 20`
- **THEN** 系统显示最近 20 条操作记录

### Requirement: LLM 集成

系统 SHALL 支持多种 LLM 提供商，采用统一的接口抽象：

#### Scenario: OpenAI 集成
- **WHEN** 配置的 LLM 提供商为 OpenAI
- **THEN** 系统使用 OpenAI Chat Completions API，支持 Function Calling
- **AND** 默认模型为 `gpt-4o`

#### Scenario: Claude 集成
- **WHEN** 配置的 LLM 提供商为 Claude
- **THEN** 系统使用 Claude Messages API，支持 Tool Use
- **AND** 默认模型为 `claude-sonnet-4-20250514`

#### Scenario: API Key 配置
- **WHEN** 系统需要调用 LLM
- **THEN** 优先使用环境变量（`OPENAI_API_KEY`/`ANTHROPIC_API_KEY`）
- **OR** 回退到配置文件中的密钥

### Requirement: Agent Loop 执行机制

系统 SHALL 实现 Agent Loop 机制，协调 LLM 和工具执行：

#### Scenario: 标准查询执行
- **WHEN** 用户提交查询
- **THEN** 系统构建系统提示词，调用 LLM
- **AND** 根据 LLM 响应决定输出结果或执行工具调用
- **AND** 循环迭代直到 LLM 输出最终结果或达到最大迭代次数

#### Scenario: 工具调用执行
- **WHEN** LLM 返回工具调用请求
- **THEN** 系统在 ModuleRegistry 中查找对应工具
- **AND** 检查工具是否危险，必要时请求用户确认
- **AND** 执行工具并返回结果给 LLM

#### Scenario: 最大迭代保护
- **WHEN** Agent Loop 迭代次数达到 10 次
- **THEN** 系统终止循环并返回警告信息

### Requirement: 工具系统

系统 SHALL 提供可扩展的工具抽象，每个工具实现 Tool trait：

#### Scenario: 工具注册
- **WHEN** 工具被创建并注册到 ModuleRegistry
- **THEN** 工具的名称、描述、参数 Schema 被索引
- **AND** 可通过名称查找和执行

#### Scenario: Shell 命令执行
- **WHEN** 工具需要执行系统命令
- **THEN** 使用 ShellExecutor 封装 `std::process::Command`
- **AND** 支持 30 秒默认超时
- **AND** 捕获 stdout、stderr 和退出码

#### Scenario: AppleScript 执行
- **WHEN** 工具需要执行 macOS 原生自动化
- **THEN** 使用 AppleScriptExecutor 调用 osascript

### Requirement: 系统使用模块 (Module A)

系统 SHALL 提供系统使用相关工具：

#### Scenario: 应用管理
- **WHEN** 用户请求应用管理操作
- **THEN** 提供 AppManagerTool，支持：
  - 列出已安装应用
  - 搜索应用
  - 获取应用信息

#### Scenario: 文件操作
- **WHEN** 用户请求文件操作
- **THEN** 提供 FileOpsTool，支持：
  - 浏览目录
  - 搜索文件
  - 复制/移动/删除文件

### Requirement: 系统管理模块 (Module B)

系统 SHALL 提供系统管理相关工具：

#### Scenario: 进程管理
- **WHEN** 用户请求进程管理
- **THEN** 提供 ProcessTool，支持：
  - 列出运行中的进程（按 CPU/内存排序）
  - 终止指定进程
  - 查看进程资源使用

#### Scenario: 权限检测
- **WHEN** 用户请求权限相关操作
- **THEN** 提供 PermissionsTool，检测和引导授权：
  - Accessibility 权限
  - Full Disk Access 权限
  - Automation 权限

### Requirement: 故障排查模块 (Module C)

系统 SHALL 提供故障排查相关工具：

#### Scenario: 日志分析
- **WHEN** 用户请求日志分析
- **THEN** 提供 LogAnalyzerTool，支持：
  - 获取指定时间范围的系统日志
  - 按类型（Error/Fault/Warning/Info）分类日志
  - 关键词搜索

#### Scenario: 智能诊断
- **WHEN** 用户请求系统诊断
- **THEN** 提供 DiagnosticsTool，收集系统状态信息

#### Scenario: 修复建议
- **WHEN** 诊断完成后
- **THEN** 提供 RepairTool，生成修复建议并支持执行

### Requirement: 性能优化模块 (Module D)

系统 SHALL 提供性能优化相关工具：

#### Scenario: 内存管理
- **WHEN** 用户请求内存相关操作
- **THEN** 提供 MemCleanTool，支持：
  - 列出内存占用最高的进程
  - 释放用户级内存缓存

#### Scenario: 磁盘分析
- **WHEN** 用户请求磁盘分析
- **THEN** 提供 DiskAnalyzeTool，分析磁盘使用情况

#### Scenario: 启动项管理
- **WHEN** 用户请求启动项管理
- **THEN** 提供 StartupTool，列出/管理登录项

### Requirement: 安全防护模块 (Module E)

系统 SHALL 提供安全防护相关工具：

#### Scenario: 隐私审计
- **WHEN** 用户请求隐私审计
- **THEN** 提供 PrivacyAuditTool，检查应用隐私权限授权状态

#### Scenario: 防火墙状态
- **WHEN** 用户请求防火墙信息
- **THEN** 提供 FirewallTool，查看防火墙开启状态

#### Scenario: 安全事件
- **WHEN** 用户请求安全事件
- **THEN** 提供 SecurityEventsTool，查看登录/sudo 等安全事件

#### Scenario: 文件加密
- **WHEN** 用户请求文件加密
- **THEN** 提供 FileVaultTool，支持文件加密/解密

### Requirement: 工具生态模块 (Module F)

系统 SHALL 提供工具生态相关工具：

#### Scenario: Homebrew 管理
- **WHEN** 用户请求 Homebrew 操作
- **THEN** 提供 BrewTool，支持：
  - 搜索公式/cask
  - 安装/更新/清理

#### Scenario: 开发环境配置
- **WHEN** 用户请求开发环境设置
- **THEN** 提供 DevEnvTool，协助配置开发环境

#### Scenario: CLI 工具链
- **WHEN** 用户请求 CLI 工具安装
- **THEN** 提供 CliToolsTool，快速安装常用 CLI 工具

### Requirement: 配置管理

系统 SHALL 管理应用程序配置：

#### Scenario: 配置加载
- **WHEN** 应用启动
- **THEN** 从 `~/.magent/config.toml` 加载配置
- **OR** 使用默认值如果配置文件不存在

#### Scenario: 配置保存
- **WHEN** 用户执行 `magent init`
- **THEN** 将配置保存到 TOML 文件

#### Scenario: 配置验证
- **WHEN** 应用启动或加载配置后
- **THEN** 验证 LLM API Key 已配置
- **AND** 返回友好错误信息如果验证失败

### Requirement: 操作历史

系统 SHALL 记录所有工具调用到审计日志：

#### Scenario: 历史记录写入
- **WHEN** 工具执行完成
- **THEN** 追加记录到 `~/.magent/history.jsonl`
- **AND** 包含时间戳、查询、工具名、参数、结果、确认状态

#### Scenario: 历史查询
- **WHEN** 用户执行 `magent history`
- **THEN** 读取并显示历史记录
- **AND** 支持按关键词过滤

### Requirement: 安全性

系统 SHALL 实现多层安全保护：

#### Scenario: 危险操作确认
- **WHEN** 工具标记为危险（`is_dangerous() == true`）
- **AND** 用户未使用 `--yes` 参数
- **THEN** 在执行前弹出确认对话框

#### Scenario: Shell 注入防护
- **WHEN** 执行 Shell 命令
- **THEN** 使用参数化调用而非字符串拼接

#### Scenario: 超时保护
- **WHEN** Shell 命令执行超长
- **THEN** 30 秒后强制终止进程

### Requirement: 兼容性

系统 SHALL 支持以下环境：

#### Scenario: macOS 版本
- **WHEN** 系统运行在 macOS 13.0+
- **THEN** 所有功能正常工作

#### Scenario: CPU 架构
- **WHEN** 系统运行
- **THEN** 支持 Apple Silicon (arm64) 和 Intel (x86_64) 通用二进制

#### Scenario: Shell 兼容
- **WHEN** 系统执行 Shell 命令
- **THEN** 支持 zsh、bash、fish

### Requirement: 性能指标

系统 SHALL 满足以下性能要求：

| 指标 | 要求 |
|------|------|
| 首次启动时间（冷启动） | ≤ 2 秒 |
| 单次命令响应时间 | ≤ 5 秒（不含网络操作） |
| 内存占用（空闲） | ≤ 100MB |
| 磁盘占用（安装后） | ≤ 50MB |

---

## MODIFIED Requirements

### Requirement: 项目元数据

| 字段 | 值 |
|------|-----|
| 项目名称 | magent (macOS Agent) |
| 版本 | v0.1.0 |
| 许可证 | MIT |
| Rust 版本要求 | 1.75+ |

---

## REMOVED Requirements

### Requirement: 本地模型支持
**Reason**: 将在 v1.0.0 中实现，当前版本专注于云端 LLM 集成
**Migration**: 用户可使用 OpenAI 或 Claude 云端 API

### Requirement: 插件机制
**Reason**: 将在 v1.0.0 中实现，当前版本为 MVP
**Migration**: 插件目录结构已预留 (`~/.magent/plugins/`)

---

## Technical Constraints

| 约束 | 说明 |
|------|------|
| 语言 | Rust |
| 最低 Rust 版本 | 1.75 |
| 最低 macOS 版本 | 13.0 (Ventura) |
| HTTP 客户端 | reqwest |
| CLI 框架 | clap |
| 异步运行时 | tokio |

---

## Acceptance Criteria

1. 所有 CLI 命令（init/doctor/config/history/query）正常工作
2. OpenAI 和 Claude 两种 LLM 后端均可正常调用
3. 六大功能模块的所有工具均可注册和执行
4. 危险操作正确触发确认对话框
5. 操作历史正确记录到 JSONL 文件
6. 配置文件正确读写 TOML 格式
7. 项目成功编译并通过测试
8. 代码符合 Rust 风格规范（fmt + clippy）

---

*规格版本：v1.0*
*最后更新：2026-05-18*
