# magent Code Wiki

> AI驱动的macOS系统管理CLI工具完整代码文档
>
> **版本**: v0.1.0
>
> **生成时间**: 2026-05-18

---

## 目录

1. [项目概述](#1-项目概述)
2. [项目架构](#2-项目架构)
3. [核心模块详解](#3-核心模块详解)
4. [关键类与函数](#4-关键类与函数)
5. [依赖关系](#5-依赖关系)
6. [运行方式](#6-运行方式)
7. [扩展指南](#7-扩展指南)

---

## 1. 项目概述

### 1.1 项目简介

**magent** (macOS Agent) 是一个通过自然语言对话来操作和管理macOS系统的命令行智能体工具。项目使用Rust语言编写，采用模块化架构，支持OpenAI和Claude两大LLM后端。

### 1.2 核心特性

| 特性 | 描述 |
|------|------|
| 自然语言交互 | 用户无需记忆复杂命令，用自然语言描述意图即可完成系统操作 |
| 六大能力模块 | 系统使用 / 系统管理 / 故障排查 / 性能优化 / 安全防护 / 工具生态 |
| LLM双后端 | 支持OpenAI Function Calling + Claude Tool Use |
| 安全优先 | Shell注入防护、危险路径校验、操作二次确认、完整审计日志 |
| 零配置体验 | Homebrew一键安装，默认配置开箱即用 |

### 1.3 技术栈

| 层级 | 技术选型 |
|------|---------|
| 核心语言 | Rust (1.75+) |
| 异步运行时 | Tokio |
| HTTP客户端 | Reqwest |
| CLI框架 | Clap |
| 序列化 | Serde |
| LLM集成 | OpenAI API / Claude API |

### 1.4 项目结构

```
magent/
├── Cargo.toml              # Rust项目配置
├── src/
│   ├── main.rs             # 程序入口
│   ├── lib.rs              # 库入口（导出模块）
│   ├── cli.rs              # CLI参数解析
│   ├── config.rs           # 配置管理
│   ├── doctor.rs           # 环境诊断
│   ├── history.rs          # 操作历史
│   ├── agent/              # Agent核心模块
│   │   ├── mod.rs          # Agent入口
│   │   ├── planner.rs      # 计划器
│   │   ├── executor.rs     # 执行器
│   │   └── formatter.rs    # 输出格式化
│   ├── llm/                # LLM集成模块
│   │   ├── mod.rs          # LLM入口
│   │   ├── types.rs        # 共享类型
│   │   ├── claude.rs       # Claude客户端
│   │   └── openai.rs       # OpenAI客户端
│   ├── tools/              # 工具系统
│   │   ├── mod.rs          # 工具入口
│   │   ├── shell.rs        # Shell执行器
│   │   ├── applescript.rs  # AppleScript执行器
│   │   └── confirm.rs      # 确认工具
│   └── modules/            # 业务模块
│       ├── mod.rs          # 模块注册表
│       ├── system_usage/   # 系统使用
│       ├── system_mgmt/    # 系统管理
│       ├── troubleshoot/   # 故障排查
│       ├── performance/    # 性能优化
│       ├── security/       # 安全防护
│       └── toolchain/      # 工具生态
└── tests/                  # 测试文件
```

---

## 2. 项目架构

### 2.1 整体架构图

```
┌─────────────────────────────────────────────────────────────┐
│                        magent CLI                           │
│  ┌──────────────────────────────────────────────────────┐  │
│  │                   main.rs                             │  │
│  │  • 命令行解析 (clap)                                  │  │
│  │  • 子命令分发 (init/doctor/config/history/query)       │  │
│  └──────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                    Agent Core (agent/)                      │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────┐    │
│  │   Planner   │  │  Executor   │  │   Formatter     │    │
│  │ 构建系统提示 │  │ 执行工具调用 │  │  格式化输出     │    │
│  └─────────────┘  └─────────────┘  └─────────────────┘    │
│         │                                    ▲              │
│         ▼                                    │              │
│  ┌─────────────────────────────────────────────────────┐   │
│  │              Agent Loop (MAX 10 iterations)          │   │
│  │   1. 调用LLM → 2. 解析响应 → 3. 执行工具 → 循环     │   │
│  └─────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
                              │
          ┌───────────────────┼───────────────────┐
          ▼                   ▼                   ▼
┌─────────────────┐ ┌─────────────────┐ ┌─────────────────┐
│  LLM (llm/)    │ │ Tools (tools/)  │ │ Modules (modules/) │
│  • OpenAI      │ │  • Shell        │ │  • system_usage  │
│  • Claude      │ │  • AppleScript  │ │  • system_mgmt   │
│  • 统一接口    │ │  • Confirm      │ │  • troubleshoot  │
└─────────────────┘ └─────────────────┘ │  • performance   │
                                        │  • security      │
                                        │  • toolchain     │
                                        └─────────────────┘
```

### 2.2 Agent Loop 工作流程

```
┌─────────────────────────────────────────────────────────────┐
│                      Agent Loop                             │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│   ┌─────────┐    ┌─────────┐    ┌─────────┐    ┌────────┐ │
│   │  Query  │───▶│ Build   │───▶│ Call    │───▶│ Parse  │ │
│   │ Input   │    │ Prompt  │    │ LLM     │    │ Finish │ │
│   └─────────┘    └─────────┘    └─────────┘    └────────┘ │
│                                            │               │
│                    ┌───────────────────────┼───────┐      │
│                    ▼                       ▼       ▼      │
│              ┌──────────┐  ┌───────────┐  ┌───────────┐ │
│              │   Stop   │  │ToolCalls  │  │ContentFilter│
│              │ (输出结果) │  │ (执行工具) │  │  (过滤)    │ │
│              └──────────┘  └─────┬─────┘  └───────────┘ │
│                                  │                       │
│                                  ▼                       │
│                           ┌──────────────┐                │
│                           │ 添加工具结果 │                │
│                           │ 继续循环      │                │
│                           └──────┬───────┘                │
│                                  │ (最多10次迭代)         │
│                                  ▼                        │
│                           ┌──────────────┐                │
│                           │ 返回格式化结果│                │
│                           └──────────────┘                │
└─────────────────────────────────────────────────────────────┘
```

### 2.3 数据流

```
用户输入 (自然语言)
       │
       ▼
┌──────────────────┐
│   CLI 解析       │
│   cli.rs         │
└────────┬─────────┘
         │
         ▼
┌──────────────────┐
│   Agent.run()    │
│   agent/mod.rs   │
└────────┬─────────┘
         │
    ┌────┴────┐
    ▼         ▼
┌───────┐ ┌────────┐
│Planner│ │Registry│
│构建提示│ │获取工具│
└───┬───┘ └───┬────┘
    │         │
    ▼         ▼
┌──────────────────┐
│   LLM.chat()    │
│   llm/mod.rs    │
└────────┬─────────┘
         │
         ▼
┌──────────────────┐
│ Executor.execute │
│ agent/executor.rs│
└────────┬─────────┘
         │
         ▼
┌──────────────────┐
│ Tool.execute()   │
│ tools/*.rs       │
└────────┬─────────┘
         │
         ▼
┌──────────────────┐
│ HistoryLog.append│
│ history.rs       │
└────────┬─────────┘
         │
         ▼
┌──────────────────┐
│ Format & Output  │
│ agent/formatter  │
└──────────────────┘
```

---

## 3. 核心模块详解

### 3.1 CLI 模块 (`src/cli.rs`)

CLI模块使用`clap`库解析命令行参数。

#### 核心结构

```rust
// 命令行入口
pub struct Cli {
    pub query: Option<String>,      // 自然语言查询
    pub json: bool,                 // JSON输出模式
    pub yes: bool,                  // 自动确认危险操作
    pub limit: Option<usize>,       // 输出数量限制
    pub command: Option<Commands>,  // 子命令
}

// 可用子命令
pub enum Commands {
    Init,                           // 初始化配置
    Doctor,                         // 环境诊断
    Config { list: bool },          // 配置管理
    History { limit, filter },      // 历史记录
}

// CLI选项（传递给Agent）
pub struct CliOptions {
    pub json: bool,
    pub yes: bool,
    pub limit: Option<usize>,
}
```

#### 使用示例

```bash
# 交互式查询
magent "检查系统健康状况"

# JSON输出
magent "检查磁盘空间" --json

# 自动确认（危险操作）
magent "清理缓存" --yes

# 子命令
magent init           # 初始化
magent doctor         # 诊断
magent config --list  # 查看配置
magent history        # 历史记录
```

### 3.2 配置模块 (`src/config.rs`)

配置模块管理应用程序配置，支持TOML格式和多种API Key来源。

#### 核心结构

```rust
pub struct AppConfig {
    pub llm_provider: LlmProvider,     // LLM提供商
    pub openai_api_key: Option<String>, // OpenAI密钥
    pub openai_model: String,          // OpenAI模型
    pub anthropic_api_key: Option<String>, // Claude密钥
    pub anthropic_model: String,        // Claude模型
    pub default_format: OutputFormat,   // 默认输出格式
}

pub enum LlmProvider {
    OpenAI,
    Claude,
}

pub enum OutputFormat {
    Friendly,  // 友好格式
    Json,      // JSON格式
}
```

#### 配置文件位置

- **配置目录**: `~/.magent/`
- **配置文件**: `~/.magent/config.toml`

#### 配置示例

```toml
llm_provider = "openai"
openai_api_key = "sk-..."
openai_model = "gpt-4o"
anthropic_api_key = "sk-ant-..."
anthropic_model = "claude-sonnet-4-20250514"
default_format = "friendly"
```

#### API Key优先级

环境变量 > 配置文件

```rust
// OpenAI: OPENAI_API_KEY 环境变量 > 配置文件
// Claude: ANTHROPIC_API_KEY 环境变量 > 配置文件
```

### 3.3 Agent 模块 (`src/agent/`)

Agent是核心编排模块，协调LLM调用和工具执行。

#### 3.3.1 Agent 结构 (`mod.rs`)

```rust
pub struct Agent {
    config: AppConfig,                    // 应用配置
    llm: Box<dyn LlmClient>,             // LLM客户端
    registry: ModuleRegistry,             // 模块注册表
    history: HistoryLog,                 // 操作历史
}
```

#### 3.3.2 Planner (`planner.rs`)

Planner负责构建系统提示词，包含可用模块和工具的描述。

```rust
pub struct Planner;

impl Planner {
    /// 构建系统提示词
    pub fn build_system_prompt(registry: &ModuleRegistry) -> String {
        // 1. 添加模块列表
        // 2. 添加工具Schema
        // 3. 添加使用规则
        // 4. 添加输出格式要求
    }
}
```

#### 3.3.3 Executor (`executor.rs`)

Executor负责工具的查找、安全检查和执行。

```rust
pub struct Executor;

impl Executor {
    /// 执行工具调用
    pub fn execute_tool_call(
        registry: &ModuleRegistry,
        tool_call: &ToolCall,
        opts: &CliOptions,
    ) -> Result<ToolOutput> {
        // 1. 在注册表中查找工具
        // 2. 检查是否危险操作
        // 3. 如需确认，弹出确认对话框
        // 4. 执行工具并返回结果
    }
}
```

#### 3.3.4 Formatter (`formatter.rs`)

Formatter负责将输出格式化为用户友好的形式。

### 3.4 LLM 模块 (`src/llm/`)

LLM模块提供统一的LLM接口，支持OpenAI和Claude。

#### 3.4.1 统一接口 (`mod.rs`)

```rust
#[async_trait]
pub trait LlmClient: Send + Sync {
    fn name(&self) -> &str;
    
    async fn chat(
        &self,
        messages: Vec<Message>,
        tools: Vec<ToolSchema>,
    ) -> Result<LlmResponse>;
}

/// 创建LLM客户端工厂函数
pub fn create_client(config: &AppConfig) -> Result<Box<dyn LlmClient>> {
    match config.llm_provider {
        LlmProvider::OpenAI => Ok(Box::new(OpenAIClient::new(...))),
        LlmProvider::Claude => Ok(Box::new(ClaudeClient::new(...))),
    }
}
```

#### 3.4.2 共享类型 (`types.rs`)

```rust
// 消息角色
pub enum MessageRole {
    System,
    User,
    Assistant,
    Tool,
}

// 消息结构
pub struct Message {
    pub role: MessageRole,
    pub content: String,
    pub tool_calls: Option<Vec<ToolCall>>,
    pub tool_call_id: Option<String>,
}

// 工具调用
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: serde_json::Value,
}

// LLM响应
pub struct LlmResponse {
    pub message: Message,
    pub finish_reason: FinishReason,
    pub usage: TokenUsage,
}

// 结束原因
pub enum FinishReason {
    Stop,           // 正常结束
    ToolCall,       // 请求工具调用
    ContentFilter,  // 内容过滤
}
```

#### 3.4.3 OpenAI 客户端 (`openai.rs`)

- API端点: `https://api.openai.com/v1/chat/completions`
- 功能调用: OpenAI Function Calling
- 模型: GPT-4o (默认)

#### 3.4.4 Claude 客户端 (`claude.rs`)

- API端点: `https://api.anthropic.com/v1/messages`
- API版本: `2023-06-01`
- 功能调用: Claude Tool Use
- 模型: Claude Sonnet 4 (默认)

### 3.5 工具系统 (`src/tools/`)

工具系统提供可执行的能力抽象。

#### 3.5.1 工具Trait (`mod.rs`)

```rust
pub trait Tool: Send + Sync {
    /// 工具唯一标识符
    fn name(&self) -> &str;
    
    /// 工具描述（用于LLM选择工具）
    fn description(&self) -> &str;
    
    /// 参数JSON Schema
    fn parameters_schema(&self) -> serde_json::Value;
    
    /// 是否危险操作（需要确认）
    fn is_dangerous(&self) -> bool;
    
    /// 执行工具
    fn execute(&self, args: &serde_json::Value) -> Result<ToolOutput>;
}

/// 工具输出
pub struct ToolOutput {
    pub content: String,
    pub is_error: bool,
    pub metadata: Option<serde_json::Value>,
}
```

#### 3.5.2 Shell执行器 (`shell.rs`)

Shell执行器封装`std::process::Command`，提供统一的命令执行能力。

```rust
pub struct ShellExecutor;

impl ShellExecutor {
    /// 执行命令（默认30秒超时）
    pub fn execute(cmd: &str, args: &[&str]) -> Result<CmdOutput>;
    
    /// 执行带自定义超时的命令
    pub fn execute_with_timeout(cmd: &str, args: &[&str], timeout: Duration) -> Result<CmdOutput>;
    
    /// 执行Shell字符串
    pub fn execute_shell(command_str: &str) -> Result<CmdOutput>;
}

/// 命令输出
pub struct CmdOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub timed_out: bool,
}
```

#### 3.5.3 AppleScript执行器 (`applescript.rs`)

AppleScript执行器用于macOS原生自动化。

#### 3.5.4 确认工具 (`confirm.rs`)

确认工具在执行危险操作前弹出用户确认对话框。

### 3.6 模块系统 (`src/modules/`)

模块系统聚合相关工具，提供领域特定的功能。

#### 3.6.1 Module Trait

```rust
pub trait Module: Send + Sync {
    fn name(&self) -> &str;                    // 模块标识符
    fn description(&self) -> &str;             // 模块描述
    fn boxed_tools(&self) -> Vec<Box<dyn Tool>>; // 包含的工具
}
```

#### 3.6.2 ModuleRegistry

```rust
pub struct ModuleRegistry {
    modules: HashMap<String, Box<dyn Module>>,
    tools: HashMap<String, Box<dyn Tool>>,
}

impl ModuleRegistry {
    pub fn new_with_defaults() -> Self;  // 创建带默认模块的注册表
    pub fn register(&mut self, module: Box<dyn Module>);
    pub fn find_tool(&self, name: &str) -> Option<&dyn Tool>;
    pub fn all_tool_schemas(&self) -> Vec<ToolSchema>;
}
```

#### 3.6.3 业务模块

| 模块 | 路径 | 描述 | 包含工具 |
|------|------|------|---------|
| system_usage | `modules/system_usage/` | 系统使用管理 | app_manager, file_ops |
| system_mgmt | `modules/system_mgmt/` | 系统管理 | process, permissions |
| troubleshoot | `modules/troubleshoot/` | 故障排查 | log_analyzer, diagnostics, repair |
| performance | `modules/performance/` | 性能优化 | memclean, disk_analyze, startup |
| security | `modules/security/` | 安全防护 | privacy_audit, firewall, security_events, file_vault |
| toolchain | `modules/toolchain/` | 工具生态 | brew, dev_env, cli_tools |

---

## 4. 关键类与函数

### 4.1 程序入口 (`main.rs`)

| 函数 | 描述 |
|------|------|
| `main()` | 程序入口，分发命令到对应处理器 |
| `run_init()` | 执行`magent init`，交互式初始化配置 |
| `run_config_show()` | 显示当前配置 |
| `run_history()` | 显示操作历史 |
| `run_agent_query()` | 执行Agent查询（核心逻辑） |
| `run_doctor_quick()` | 快速诊断（初始化时使用） |

### 4.2 Agent 模块

| 类/函数 | 文件 | 描述 |
|---------|------|------|
| `Agent` | `agent/mod.rs` | Agent主结构，协调LLM和工具 |
| `Agent::new()` | `agent/mod.rs` | 创建Agent实例 |
| `Agent::run()` | `agent/mod.rs` | 执行Agent循环 |
| `Planner` | `agent/planner.rs` | 计划器，构建系统提示词 |
| `Planner::build_system_prompt()` | `agent/planner.rs` | 构建完整系统提示词 |
| `Executor` | `agent/executor.rs` | 执行器，运行工具 |
| `Executor::execute_tool_call()` | `agent/executor.rs` | 执行单个工具调用 |

### 4.3 LLM 模块

| 类/函数 | 文件 | 描述 |
|---------|------|------|
| `LlmClient` trait | `llm/mod.rs` | LLM客户端统一接口 |
| `create_client()` | `llm/mod.rs` | LLM客户端工厂函数 |
| `Message` | `llm/types.rs` | 对话消息结构 |
| `ToolCall` | `llm/types.rs` | 工具调用请求 |
| `LlmResponse` | `llm/types.rs` | LLM响应结构 |
| `FinishReason` | `llm/types.rs` | 响应结束原因枚举 |
| `OpenAIClient` | `llm/openai.rs` | OpenAI API客户端 |
| `ClaudeClient` | `llm/claude.rs` | Claude API客户端 |

### 4.4 工具系统

| 类/函数 | 文件 | 描述 |
|---------|------|------|
| `Tool` trait | `tools/mod.rs` | 工具抽象接口 |
| `ToolOutput` | `tools/mod.rs` | 工具输出结构 |
| `ToolRegistry` | `tools/mod.rs` | 工具注册表 |
| `ShellExecutor` | `tools/shell.rs` | Shell命令执行器 |
| `ShellExecutor::execute()` | `tools/shell.rs` | 执行系统命令 |
| `ShellExecutor::execute_shell()` | `tools/shell.rs` | 执行Shell字符串 |
| `CmdOutput` | `tools/shell.rs` | 命令输出结构 |
| `AppleScriptExecutor` | `tools/applescript.rs` | AppleScript执行器 |
| `ConfirmTool` | `tools/confirm.rs` | 危险操作确认工具 |

### 4.5 业务模块

| 类/函数 | 文件 | 描述 |
|---------|------|------|
| `Module` trait | `modules/mod.rs` | 模块抽象接口 |
| `ModuleRegistry` | `modules/mod.rs` | 模块注册表 |
| `SystemUsageModule` | `modules/system_usage/mod.rs` | 系统使用模块 |
| `SystemMgmtModule` | `modules/system_mgmt/mod.rs` | 系统管理模块 |
| `TroubleshootModule` | `modules/troubleshoot/mod.rs` | 故障排查模块 |
| `PerformanceModule` | `modules/performance/mod.rs` | 性能优化模块 |
| `SecurityModule` | `modules/security/mod.rs` | 安全防护模块 |
| `ToolchainModule` | `modules/toolchain/mod.rs` | 工具生态模块 |

### 4.6 工具实现

| 工具 | 描述 | 参数 |
|------|------|------|
| `process` | 进程管理 | action: list/kill/usage, pid, limit, sort_by |
| `mem_clean` | 内存清理 | action: list/clean, level |
| `disk_analyze` | 磁盘分析 | action: analyze/cleanup |
| `startup` | 启动项管理 | action: list/disable/enable |
| `log_analyzer` | 日志分析 | action: fetch/search, predicate, keyword, last |
| `diagnostics` | 系统诊断 | action: check/repair |
| `repair` | 修复建议 | action: suggest/apply |
| `privacy_audit` | 隐私审计 | action: list_services/check_service |
| `firewall` | 防火墙管理 | action: status/list_blocked |
| `security_events` | 安全事件 | action: logins/sudo_events/failed_logins |
| `file_vault` | 文件加密 | action: encrypt/decrypt/list_methods |
| `app_manager` | 应用管理 | action: list/search/info |
| `file_ops` | 文件操作 | action: browse/search/copy/move/delete |
| `brew` | Homebrew管理 | action: search/install/upgrade/cleanup |
| `dev_env` | 开发环境 | action: setup/check/configure |
| `cli_tools` | CLI工具 | action: install/list/recommend |

### 4.7 配置与历史

| 类/函数 | 文件 | 描述 |
|---------|------|------|
| `AppConfig` | `config.rs` | 应用配置结构 |
| `AppConfig::load()` | `config.rs` | 加载配置 |
| `AppConfig::save()` | `config.rs` | 保存配置 |
| `AppConfig::validate()` | `config.rs` | 验证配置 |
| `HistoryLog` | `history.rs` | 历史日志管理 |
| `HistoryLog::append()` | `history.rs` | 添加历史记录 |
| `HistoryLog::query()` | `history.rs` | 查询历史记录 |
| `HistoryLog::recent()` | `history.rs` | 获取最近记录 |
| `HistoryEntry` | `history.rs` | 历史条目结构 |

---

## 5. 依赖关系

### 5.1 项目依赖 (`Cargo.toml`)

```toml
[dependencies]
# CLI框架
clap = { version = "4.5", features = ["derive", "string"] }

# 异步运行时
tokio = { version = "1.40", features = ["full"] }

# HTTP客户端
reqwest = { version = "0.12", features = ["json", "rustls-tls"], default-features = false }

# 序列化
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# 配置
toml = "0.8"

# 错误处理
anyhow = "1.0"
thiserror = "2.0"

# 时间
chrono = { version = "0.4", features = ["serde"] }

# 路径
directories = "6.0"

# 终端UI
console = "0.15"
dialoguer = "0.11"
indicatif = "0.17"

# 异步Trait
async-trait = "0.1"

[dev-dependencies]
assert_cmd = "2.0"
predicates = "3.1"
tempfile = "3.14"
tokio-test = "0.4"
```

### 5.2 模块依赖关系图

```
┌─────────────────────────────────────────────────────────────┐
│                      main.rs                                │
└──────────────────────────┬──────────────────────────────────┘
                           │
           ┌───────────────┼───────────────┬───────────────┐
           ▼               ▼               ▼               ▼
    ┌────────────┐  ┌───────────┐  ┌───────────┐  ┌──────────┐
    │   cli.rs   │  │ config.rs │  │history.rs │  │doctor.rs │
    └────────────┘  └───────────┘  └───────────┘  └──────────┘
                           │               │
           ┌───────────────┴───────────────┘
           ▼
    ┌─────────────────────────────────────────────────────┐
    │                    agent/mod.rs                      │
    │              Agent (协调LLM和工具)                    │
    └─────────────────────────┬───────────────────────────┘
                              │
        ┌─────────────────────┼─────────────────────┐
        ▼                     ▼                     ▼
 ┌────────────┐        ┌────────────┐        ┌────────────┐
 │ planner.rs │        │executor.rs │        │formatter.rs│
 └────────────┘        └─────┬──────┘        └────────────┘
                              │
           ┌──────────────────┼──────────────────┐
           ▼                  ▼                  ▼
    ┌────────────┐     ┌────────────┐     ┌────────────┐
    │ llm/mod.rs │     │tools/mod.rs│     │modules/mod │
    └─────┬──────┘     └─────┬──────┘     └─────┬──────┘
          │                   │                  │
          ▼                   ▼                  ▼
   ┌───────────┐       ┌───────────┐       ┌───────────┐
   │claude.rs  │       │ shell.rs  │       │system_usage│
   │openai.rs  │       │applescript│       │system_mgmt │
   │types.rs   │       │ confirm.rs│       │troubleshoot│
   └───────────┘       └───────────┘       │performance │
                                          │ security   │
                                          │ toolchain  │
                                          └───────────┘
```

### 5.3 关键设计决策

| 决策 | 说明 |
|------|------|
| 使用Trait对象作为LLM客户端 | `Box<dyn LlmClient>`支持运行时选择LLM提供商 |
| 工具返回Result | 工具执行可能失败，需要错误处理 |
| 危险操作确认 | `is_dangerous()`方法标识需要确认的操作 |
| 历史JSONL | 追加写入的JSONL格式便于查看和tail |
| 配置优先级 | 环境变量 > 配置文件，提供灵活性 |

---

## 6. 运行方式

### 6.1 编译项目

```bash
# 克隆仓库
git clone https://github.com/guoqinchen/macOSAgent.git
cd macOSAgent/magent

# 编译
cargo build --release

# 运行（开发模式）
cargo run -- "检查系统健康状况"

# 运行测试
cargo test

# 代码格式化
cargo fmt

# 代码检查
cargo clippy
```

### 6.2 安装使用

```bash
# Homebrew安装（推荐）
brew tap guoqinchen/magent
brew install magent

# 或使用安装脚本
cd scripts
bash install.sh
```

### 6.3 初始化配置

```bash
# 首次运行
magent init

# 交互式设置：
# 1. 选择LLM提供商（OpenAI/Claude）
# 2. 输入API Key
# 3. 自动保存到 ~/.magent/config.toml
```

### 6.4 环境变量配置

```bash
# OpenAI
export OPENAI_API_KEY="sk-..."

# Claude
export ANTHROPIC_API_KEY="sk-ant-..."

# 使用自定义配置路径
export MAGENT_CONFIG_PATH="/path/to/config.toml"
```

### 6.5 常用命令

```bash
# Agent查询
magent "检查系统健康状况"
magent "清理内存"
magent "查看进程" --limit 20

# 子命令
magent init              # 初始化
magent doctor            # 环境诊断
magent config --list     # 查看配置
magent history           # 查看历史

# 选项
magent "检查磁盘" --json      # JSON输出
magent "删除文件" --yes        # 自动确认
```

### 6.6 输出格式

```bash
# 友好输出（默认）
$ magent "检查系统健康状况"
🔍 正在扫描系统...
✅ CPU: 23% — 正常
⚠️ 内存: 87% — 建议清理
💡 运行 `magent optimize --memory` 释放内存

# JSON输出（脚本集成）
$ magent "检查系统健康状况" --json
{
  "cpu": { "usage": 23, "status": "ok" },
  "memory": { "usage": 87, "status": "warning" },
  "disk": { "free": 142, "total": 512, "status": "ok" }
}
```

---

## 7. 扩展指南

### 7.1 添加新模块

1. 在`src/modules/`下创建新目录（如`my_module/`）

2. 创建`my_module/mod.rs`：

```rust
pub mod tool1;
pub mod tool2;

use crate::modules::Module;
use crate::tools::Tool;

pub struct MyModule {
    tool1: tool1::MyTool1,
    tool2: tool2::MyTool2,
}

impl MyModule {
    pub fn new() -> Self {
        Self {
            tool1: tool1::MyTool1::new(),
            tool2: tool2::MyTool2::new(),
        }
    }
}

impl Module for MyModule {
    fn name(&self) -> &str {
        "my_module"
    }

    fn description(&self) -> &str {
        "我的自定义模块"
    }

    fn boxed_tools(&self) -> Vec<Box<dyn Tool>> {
        vec![
            Box::new(self.tool1.clone()),
            Box::new(self.tool2.clone()),
        ]
    }
}
```

3. 在`src/modules/mod.rs`中注册：

```rust
pub mod my_module;
```

4. 在`ModuleRegistry::new_with_defaults()`中注册：

```rust
registry.register(Box::new(my_module::MyModule::new()));
```

### 7.2 添加新工具

1. 在对应模块中创建工具实现：

```rust
use crate::tools::{Tool, ToolOutput};

pub struct MyTool;

impl MyTool {
    pub fn new() -> Self {
        Self
    }
}

impl Tool for MyTool {
    fn name(&self) -> &str {
        "my_tool"
    }

    fn description(&self) -> &str {
        "我的工具描述"
    }

    fn parameters_schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "param1": {
                    "type": "string",
                    "description": "参数描述"
                }
            }
        })
    }

    fn is_dangerous(&self) -> bool {
        false  // 或 true 如果是危险操作
    }

    fn execute(&self, args: &serde_json::Value) -> anyhow::Result<ToolOutput> {
        // 实现工具逻辑
        Ok(ToolOutput::success("操作成功"))
    }
}
```

### 7.3 添加新LLM提供商

1. 在`src/llm/`中创建新文件（如`gemini.rs`）

2. 实现`LlmClient` trait：

```rust
use async_trait::async_trait;
use crate::llm::{LlmClient, LlmResponse, Message, ToolSchema};

pub struct GeminiClient {
    api_key: String,
    model: String,
}

#[async_trait]
impl LlmClient for GeminiClient {
    fn name(&self) -> &str {
        "gemini"
    }

    async fn chat(
        &self,
        messages: Vec<Message>,
        tools: Vec<ToolSchema>,
    ) -> anyhow::Result<LlmResponse> {
        // 实现API调用逻辑
    }
}
```

3. 在`llm/mod.rs`的`create_client()`中添加支持

### 7.4 安全考虑

| 机制 | 说明 |
|------|------|
| 危险操作确认 | `is_dangerous()`标识的操作执行前需用户确认 |
| Shell注入防护 | 使用参数化调用而非字符串拼接 |
| 路径安全检查 | 防止目录遍历攻击 |
| 审计日志 | 所有操作记录到`~/.magent/history.jsonl` |
| 超时保护 | 命令执行有30秒默认超时 |

---

## 附录

### A. 术语表

| 术语 | 说明 |
|------|------|
| Agent Loop | Agent的循环执行机制，调用LLM并根据响应执行工具 |
| Tool | 可执行的能力单元，由Agent调用 |
| Module | 聚合相关工具的领域模块 |
| Function Calling | OpenAI的函数调用机制 |
| Tool Use | Claude的工具使用机制 |
| System Prompt | 系统提示词，定义Agent的行为规则 |

### B. 相关文档

| 文档 | 路径 |
|------|------|
| README | `../README.md` |
| 设计文档 | `../DESIGN.md` |
| 产品需求 | `../PRD.md` |
| 系统设计 | `../system_design.md` |
| 类图 | `../class-diagram.mermaid` |
| 时序图 | `../sequence-diagram.mermaid` |

### C. 联系方式

- GitHub: https://github.com/guoqinchen/macOSAgent
- 问题反馈: https://github.com/guoqinchen/macOSAgent/issues

---

*本文档由代码分析自动生成，如有疑问请联系项目维护者。*
