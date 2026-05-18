# magent 系统架构设计文档

> **版本**：v1.0  
> **日期**：2026-05-17  
> **架构师**：高见远（Gao）  
> **技术栈**：Rust + clap v4 + reqwest + serde_json + toml

---

## 1. 实现方案与框架选型

### 1.1 整体架构模式：Agent Loop

magent 采用 **Agent Loop** 架构模式，核心流程为：

```
用户输入 → LLM 理解意图 → 选择模块/工具 → 执行 → 格式化输出
```

详细的 Agent Loop 流程：

1. **输入解析**：clap 解析 CLI 参数，识别子命令或自然语言查询
2. **配置加载**：从 `~/.magent/config.toml` 读取配置（API Key、默认模型等）
3. **意图理解**：将用户自然语言 + 可用工具列表发送给 LLM，LLM 返回结构化的工具调用意图
4. **工具路由**：根据 LLM 返回的工具名，从 Module Registry 中查找对应 Tool
5. **安全确认**：若工具标记为 `dangerous`，弹出二次确认提示
6. **执行调用**：通过 `std::process::Command` 或 `osascript` 执行系统命令
7. **结果回传**：将工具执行结果返回 LLM，LLM 生成最终自然语言回答
8. **格式化输出**：根据 `--json` 标志选择友好格式或 JSON 格式输出
9. **审计记录**：将本次操作写入 `~/.magent/history.jsonl`

### 1.2 核心技术挑战

| 挑战 | 解决方案 |
|------|---------|
| LLM 返回非结构化/幻觉输出 | 使用 Function Calling / Tool Use API，强制 LLM 返回结构化 JSON；本地做 schema 校验 |
| macOS 系统命令兼容性 | 封装 `ShellTool`，统一错误处理；版本检测后降级 |
| 危险操作安全风险 | `is_dangerous()` 标记 + 二次确认 + 审计日志 |
| 异步 LLM 调用 vs 同步系统命令 | LLM 调用用 `reqwest` async；系统命令用 `std::process::Command` 同步；Agent Loop 在 tokio runtime 中协调 |
| 多 LLM 提供商适配 | 统一 `LlmClient` trait，OpenAI/Claude 各自实现 |

### 1.3 框架与依赖选型

| 依赖 | 版本 | 用途 | 选型理由 |
|------|------|------|---------|
| clap | ^4.5 | CLI 参数解析 | Rust 生态最成熟的 CLI 框架，derive macro 开发效率高 |
| reqwest | ^0.12 | HTTP 客户端 | 调用 LLM API，支持 async + TLS |
| serde | ^1.0 | 序列化/反序列化 | Rust 生态基石，JSON/TOML 全覆盖 |
| serde_json | ^1.0 | JSON 处理 | LLM 请求/响应 + `--json` 输出 |
| toml | ^0.8 | 配置文件解析 | 用户友好的配置格式 |
| tokio | ^1.40 | 异步运行时 | reqwest async 依赖；Agent Loop 协调 |
| anyhow | ^1.0 | 错误处理 | 简化错误传播，应用层统一错误类型 |
| chrono | ^0.4 | 时间处理 | 审计日志时间戳、时间格式化 |
| directories | ^6.0 | 路径管理 | 跨平台获取 `~/.magent` 路径 |
| dialoguer | ^0.11 | 交互式确认 | 危险操作二次确认 UI |
| console | ^0.15 | 终端样式 | 友好格式输出（颜色、图标） |
| indicatif | ^0.17 | 进度指示 | 长时间操作（LLM 调用、系统扫描）的进度条 |

---

## 2. 文件列表及相对路径

> **注**：`scripts/` 目录已迁移至项目根目录（`scripts/install.sh`）。

```
magent/                                  # ← 项目根 /magent/
├── Cargo.toml                          # 项目清单 + 依赖声明
├── Cargo.lock                          # 依赖锁定
├── README.md                           # crate 自述（重定向至项目根 README）
└── src/
    ├── main.rs                         # 入口：CLI 解析 → 分发子命令/Agent Loop
    ├── cli.rs                          # clap derive 定义（Cli, Commands enum）
    ├── config.rs                       # 配置管理（加载/保存 config.toml）
    ├── lib.rs                          # 库入口
    ├── agent/
    │   ├── mod.rs                      # Agent Loop 编排（run_agent 函数）
    │   ├── planner.rs                  # LLM 意图理解 + 工具选择
    │   ├── executor.rs                 # 工具执行 + 安全确认
    │   └── formatter.rs               # 输出格式化（友好/JSON）
    ├── llm/
    │   ├── mod.rs                      # LlmClient trait + 工厂函数
    │   ├── openai.rs                   # OpenAI Chat Completion + Function Calling
    │   ├── claude.rs                   # Claude Messages API + Tool Use
    │   └── types.rs                    # 通用 LLM 请求/响应类型
    ├── modules/
    │   ├── mod.rs                      # Module trait + ModuleRegistry
    │   ├── system_usage/
    │   │   ├── mod.rs                  # SystemUsageModule 实现
    │   │   ├── app_manager.rs          # App 管理工具（list/search/install/uninstall）
    │   │   └── file_ops.rs            # 文件操作工具（browse/search/copy/move/delete/trash）
    │   ├── system_mgmt/
    │   │   ├── mod.rs                  # SystemMgmtModule 实现
    │   │   ├── process.rs              # 进程管理工具（list/kill/usage）
    │   │   └── permissions.rs          # 权限检测工具（check/request）
    │   ├── troubleshoot/
    │   │   ├── mod.rs                  # TroubleshootModule 实现
    │   │   ├── log_analyzer.rs         # 日志分析工具（log show 解析 + 分类）
    │   │   ├── diagnostics.rs          # 智能诊断（症状→原因推断）
    │   │   └── repair.rs              # 修复建议（诊断→修复命令生成 + 确认执行）
    │   ├── performance/
    │   │   ├── mod.rs                  # PerformanceModule 实现
    │   │   ├── memclean.rs             # 内存清理
    │   │   ├── disk_analyze.rs         # 磁盘分析
    │   │   └── startup.rs             # 启动项管理
    │   └── toolchain/
    │       ├── mod.rs                  # ToolchainModule 实现
    │       ├── brew.rs                 # Homebrew 管理
    │       ├── dev_env.rs              # 开发环境配置
    │       └── cli_tools.rs            # CLI 工具安装
    ├── tools/
    │   ├── mod.rs                      # Tool trait + ToolRegistry
    │   ├── shell.rs                    # Shell 命令执行（std::process::Command 封装）
    │   ├── applescript.rs              # AppleScript 执行（osascript 封装）
    │   └── confirm.rs                  # 危险操作二次确认（dialoguer）
    ├── history.rs                      # 审计日志（history.jsonl 追加写入 + 查询）
    └── doctor.rs                       # magent doctor（环境诊断 + 依赖检查）
```

### 文件职责说明

| 文件 | 职责 |
|------|------|
| `src/main.rs` | 程序入口，初始化配置，解析 CLI 参数，分发到子命令或 Agent Loop |
| `src/cli.rs` | 定义 clap 的 `Cli` struct 和 `Commands` enum，包含所有子命令和全局选项 |
| `src/config.rs` | `AppConfig` struct，加载/保存/校验 `~/.magent/config.toml` |
| `src/agent/mod.rs` | `Agent` struct，编排完整 Agent Loop（构建 prompt → 调用 LLM → 路由工具 → 循环） |
| `src/agent/planner.rs` | 构建 system prompt（包含工具列表 schema），调用 LLM 获取工具调用意图 |
| `src/agent/executor.rs` | 根据工具名查找并执行，处理安全确认，返回执行结果 |
| `src/agent/formatter.rs` | `format_output()` 函数：友好格式（console 颜色+图标）或 JSON 序列化 |
| `src/llm/mod.rs` | `LlmClient` trait 定义 + `create_client()` 工厂函数 |
| `src/llm/openai.rs` | OpenAI Chat Completion API 实现，含 Function Calling |
| `src/llm/claude.rs` | Claude Messages API 实现，含 Tool Use |
| `src/llm/types.rs` | `Message`、`LlmResponse`、`ToolCall`、`ToolResult` 等通用类型 |
| `src/modules/mod.rs` | `Module` trait + `ModuleRegistry`（注册/查找模块和工具） |
| `src/modules/system_usage/mod.rs` | `SystemUsageModule`，聚合 App 管理 + 文件操作工具 |
| `src/modules/system_usage/app_manager.rs` | App 列表/搜索/安装/卸载，调用 `mdfind`/`system_profiler`/brew |
| `src/modules/system_usage/file_ops.rs` | 文件浏览/搜索/复制/移动/删除/Trash，调用 `find`/`mv`/`rm`/osascript |
| `src/modules/system_mgmt/mod.rs` | `SystemMgmtModule`，聚合进程管理 + 权限检测工具 |
| `src/modules/system_mgmt/process.rs` | 进程列表/kill/资源占用，调用 `ps`/`kill`/`top` |
| `src/modules/system_mgmt/permissions.rs` | 权限检测/引导，调用 `tccutil`/osascript |
| `src/modules/troubleshoot/mod.rs` | `TroubleshootModule`，聚合日志分析 + 诊断 + 修复工具 |
| `src/modules/troubleshoot/log_analyzer.rs` | 系统日志解析，调用 `log show` + 错误分类 |
| `src/modules/troubleshoot/diagnostics.rs` | 智能诊断，收集系统状态 → LLM 推断原因 |
| `src/modules/troubleshoot/repair.rs` | 修复建议生成 + 用户确认后执行修复命令 |
| `src/tools/mod.rs` | `Tool` trait + `ToolRegistry`（注册/查找/列出所有工具） |
| `src/tools/shell.rs` | `ShellTool`，封装 `std::process::Command`，统一输出捕获和错误处理 |
| `src/tools/applescript.rs` | `AppleScriptTool`，封装 `osascript -e`，处理 AppleScript 执行 |
| `src/tools/confirm.rs` | `ConfirmTool`，危险操作确认对话框（dialoguer::Confirm） |
| `src/history.rs` | `HistoryLog`，JSONL 追加写入 + 查询 + 统计 |
| `src/doctor.rs` | `run_doctor()`，检查 Rust 版本、API Key 配置、macOS 版本、权限状态 |

---

## 3. 数据结构与接口

### 3.1 类图

```mermaid
classDiagram
    direction TB

    class Agent {
        -config: AppConfig
        -llm: Box~dyn LlmClient~
        -registry: ModuleRegistry
        -history: HistoryLog
        +new(config: AppConfig) Agent
        +run(query: String, opts: &CliOptions) Result~AgentOutput~
        -build_system_prompt() String
        -call_llm(messages: Vec~Message~) Result~LlmResponse~
        -route_tool_call(call: ToolCall) Result~ToolOutput~
        -confirm_if_dangerous(tool: &dyn Tool, args: &Value) Result~bool~
    }

    class AppConfig {
        +llm_provider: LlmProvider
        +openai_api_key: Option~String~
        +openai_model: String
        +anthropic_api_key: Option~String~
        +anthropic_model: String
        +default_format: OutputFormat
        +load() Result~AppConfig~
        +save(&self) Result~()~
        +config_dir() PathBuf
        +config_path() PathBuf
    }

    class LlmProvider {
        <<enum>>
        OpenAI
        Claude
    }

    class OutputFormat {
        <<enum>>
        Friendly
        Json
    }

    class LlmClient {
        <<trait>>
        +name() &str
        +chat(messages: Vec~Message~, tools: Vec~ToolSchema~) Future~Result~LlmResponse~~
    }

    class OpenAIClient {
        -api_key: String
        -model: String
        -client: reqwest::Client
        +name() &str
        +chat(messages, tools) Result~LlmResponse~
    }

    class ClaudeClient {
        -api_key: String
        -model: String
        -client: reqwest::Client
        +name() &str
        +chat(messages, tools) Result~LlmResponse~
    }

    class Message {
        +role: MessageRole
        +content: String
        +tool_calls: Option~Vec~ToolCall~~
        +tool_call_id: Option~String~
    }

    class MessageRole {
        <<enum>>
        System
        User
        Assistant
        Tool
    }

    class LlmResponse {
        +message: Message
        +finish_reason: FinishReason
        +usage: TokenUsage
    }

    class ToolCall {
        +id: String
        +name: String
        +arguments: Value
    }

    class ToolResult {
        +tool_call_id: String
        +output: String
        +is_error: bool
    }

    class ToolSchema {
        +name: String
        +description: String
        +parameters: Value
    }

    class Module {
        <<trait>>
        +name() &str
        +description() &str
        +tools() Vec~&dyn Tool~
    }

    class ModuleRegistry {
        -modules: HashMap~String, Box~dyn Module~~
        -tool_index: HashMap~String, &dyn Tool~
        +register(module: Box~dyn Module~)
        +find_tool(name: &str) Option~&dyn Tool~
        +all_tool_schemas() Vec~ToolSchema~
        +all_modules() Vec~&dyn Module~
    }

    class SystemUsageModule {
        -app_manager: AppManagerTool
        -file_ops: FileOpsTool
        +name() &str
        +description() &str
        +tools() Vec~&dyn Tool~
    }

    class SystemMgmtModule {
        -process: ProcessTool
        -permissions: PermissionsTool
        +name() &str
        +description() &str
        +tools() Vec~&dyn Tool~
    }

    class TroubleshootModule {
        -log_analyzer: LogAnalyzerTool
        -diagnostics: DiagnosticsTool
        -repair: RepairTool
        +name() &str
        +description() &str
        +tools() Vec~&dyn Tool~
    }

    class Tool {
        <<trait>>
        +name() &str
        +description() &str
        +parameters_schema() Value
        +is_dangerous() bool
        +execute(args: &Value) Result~ToolOutput~
    }

    class AppManagerTool {
        +name() &str
        +description() &str
        +parameters_schema() Value
        +is_dangerous() bool
        +execute(args: &Value) Result~ToolOutput~
        -list_apps() Result~Vec~AppInfo~~
        -search_app(query: &str) Result~Vec~AppInfo~~
        -install_app(name: &str) Result~ToolOutput~
        -uninstall_app(name: &str) Result~ToolOutput~
    }

    class FileOpsTool {
        +name() &str
        +description() &str
        +parameters_schema() Value
        +is_dangerous() bool
        +execute(args: &Value) Result~ToolOutput~
        -browse(path: &str) Result~DirListing~
        -search(pattern: &str, dir: &str) Result~Vec~PathBuf~~
        -move_file(src: &str, dst: &str) Result~ToolOutput~
        -delete_file(path: &str) Result~ToolOutput~
        -trash_file(path: &str) Result~ToolOutput~
    }

    class ProcessTool {
        +name() &str
        +description() &str
        +parameters_schema() Value
        +is_dangerous() bool
        +execute(args: &Value) Result~ToolOutput~
        -list_processes() Result~Vec~ProcessInfo~~
        -kill_process(pid: u32) Result~ToolOutput~
        -get_usage(pid: u32) Result~ResourceUsage~
    }

    class PermissionsTool {
        +name() &str
        +description() &str
        +parameters_schema() Value
        +is_dangerous() bool
        +execute(args: &Value) Result~ToolOutput~
        -check_permission(perm: PermissionType) Result~PermissionStatus~
        -request_permission(perm: PermissionType) Result~ToolOutput~
    }

    class LogAnalyzerTool {
        +name() &str
        +description() &str
        +parameters_schema() Value
        +is_dangerous() bool
        +execute(args: &Value) Result~ToolOutput~
        -fetch_logs(predicate: &str, last: Duration) Result~String~
        -classify_errors(raw: &str) Result~Vec~LogEntry~~
    }

    class DiagnosticsTool {
        +name() &str
        +description() &str
        +parameters_schema() Value
        +is_dangerous() bool
        +execute(args: &Value) Result~ToolOutput~
        -collect_system_state() Result~SystemState~
    }

    class RepairTool {
        +name() &str
        +description() &str
        +parameters_schema() Value
        +is_dangerous() bool
        +execute(args: &Value) Result~ToolOutput~
    }

    class ToolOutput {
        +content: String
        +is_error: bool
        +metadata: Option~Value~
    }

    class HistoryLog {
        -path: PathBuf
        +new() HistoryLog
        +append(entry: HistoryEntry) Result~()~
        +query(filter: HistoryFilter) Result~Vec~HistoryEntry~~
        +recent(n: usize) Result~Vec~HistoryEntry~~
    }

    class HistoryEntry {
        +timestamp: DateTime~Utc~
        +query: String
        +tool_name: String
        +tool_args: Value
        +result: String
        +confirmed: bool
    }

    class ShellExecutor {
        +execute(cmd: &str, args: &[&str]) Result~CmdOutput~
        +execute_with_input(cmd: &str, args: &[&str], input: &str) Result~CmdOutput~
    }

    class AppleScriptExecutor {
        +execute(script: &str) Result~String~
    }

    class CliOptions {
        +json: bool
        +yes: bool
        +limit: Option~usize~
    }

    Agent --> AppConfig : holds
    Agent --> LlmClient : uses
    Agent --> ModuleRegistry : uses
    Agent --> HistoryLog : uses
    Agent --> CliOptions : reads
    AppConfig --> LlmProvider
    AppConfig --> OutputFormat
    LlmClient <|.. OpenAIClient : implements
    LlmClient <|.. ClaudeClient : implements
    OpenAIClient --> reqwest::Client
    ClaudeClient --> reqwest::Client
    Module <|.. SystemUsageModule : implements
    Module <|.. SystemMgmtModule : implements
    Module <|.. TroubleshootModule : implements
    SystemUsageModule --> AppManagerTool
    SystemUsageModule --> FileOpsTool
    SystemMgmtModule --> ProcessTool
    SystemMgmtModule --> PermissionsTool
    TroubleshootModule --> LogAnalyzerTool
    TroubleshootModule --> DiagnosticsTool
    TroubleshootModule --> RepairTool
    Tool <|.. AppManagerTool : implements
    Tool <|.. FileOpsTool : implements
    Tool <|.. ProcessTool : implements
    Tool <|.. PermissionsTool : implements
    Tool <|.. LogAnalyzerTool : implements
    Tool <|.. DiagnosticsTool : implements
    Tool <|.. RepairTool : implements
    ModuleRegistry --> Module : registers
    LlmResponse --> Message
    LlmResponse --> TokenUsage
    Message --> MessageRole
    Message --> ToolCall
    ToolResult --> ToolOutput
```

### 3.2 核心 Trait 定义

#### Module Trait

```rust
/// 能力模块 trait，每个模块聚合一组相关工具
pub trait Module: Send + Sync {
    /// 模块唯一标识名（如 "system_usage"）
    fn name(&self) -> &str;

    /// 模块人类可读描述（用于 system prompt）
    fn description(&self) -> &str;

    /// 模块提供的所有工具
    fn tools(&self) -> Vec<&dyn Tool>;
}
```

#### Tool Trait

```rust
/// 工具 trait，每个工具对应一个可执行的系统能力
pub trait Tool: Send + Sync {
    /// 工具唯一标识名（如 "app_list"）
    fn name(&self) -> &str;

    /// 工具描述（LLM 用于选择工具的依据）
    fn description(&self) -> &str;

    /// JSON Schema 描述的参数结构（LLM Function Calling 参数定义）
    fn parameters_schema(&self) -> serde_json::Value;

    /// 是否为危险操作（需要二次确认）
    fn is_dangerous(&self) -> bool;

    /// 执行工具，返回结果
    fn execute(&self, args: &serde_json::Value) -> anyhow::Result<ToolOutput>;
}
```

#### LlmClient Trait

```rust
/// LLM 客户端 trait，统一 OpenAI / Claude 接口
#[async_trait]
pub trait LlmClient: Send + Sync {
    /// 提供商名称
    fn name(&self) -> &str;

    /// 发送对话请求（含工具列表），返回 LLM 响应
    async fn chat(
        &self,
        messages: Vec<Message>,
        tools: Vec<ToolSchema>,
    ) -> anyhow::Result<LlmResponse>;
}
```

### 3.3 核心数据结构

```rust
/// CLI 全局选项
pub struct CliOptions {
    pub json: bool,           // --json 输出模式
    pub yes: bool,            // --yes 自动确认
    pub limit: Option<usize>, // --limit 输出数量限制
}

/// LLM 对话消息
#[derive(Serialize, Deserialize, Clone)]
pub struct Message {
    pub role: MessageRole,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub enum MessageRole {
    System,
    User,
    Assistant,
    Tool,
}

/// LLM 工具调用请求
#[derive(Serialize, Deserialize, Clone)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: serde_json::Value,
}

/// LLM 工具调用结果
#[derive(Serialize, Deserialize)]
pub struct ToolResult {
    pub tool_call_id: String,
    pub output: String,
    pub is_error: bool,
}

/// LLM 响应
#[derive(Serialize, Deserialize)]
pub struct LlmResponse {
    pub message: Message,
    pub finish_reason: FinishReason,
    pub usage: TokenUsage,
}

#[derive(Serialize, Deserialize)]
pub enum FinishReason {
    Stop,
    ToolCall,
    ContentFilter,
}

#[derive(Serialize, Deserialize)]
pub struct TokenUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

/// 工具输出
#[derive(Serialize, Deserialize)]
pub struct ToolOutput {
    pub content: String,
    pub is_error: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

/// 工具 Schema（提供给 LLM 的工具描述）
#[derive(Serialize, Deserialize, Clone)]
pub struct ToolSchema {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

/// 配置文件结构
#[derive(Serialize, Deserialize)]
pub struct AppConfig {
    pub llm_provider: LlmProvider,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openai_api_key: Option<String>,
    #[serde(default = "default_openai_model")]
    pub openai_model: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anthropic_api_key: Option<String>,
    #[serde(default = "default_claude_model")]
    pub anthropic_model: String,
    #[serde(default)]
    pub default_format: OutputFormat,
}

#[derive(Serialize, Deserialize)]
pub enum LlmProvider {
    OpenAI,
    Claude,
}

#[derive(Serialize, Deserialize, Default)]
pub enum OutputFormat {
    #[default]
    Friendly,
    Json,
}

/// 审计日志条目
#[derive(Serialize, Deserialize)]
pub struct HistoryEntry {
    pub timestamp: String,       // ISO 8601
    pub query: String,
    pub tool_name: String,
    pub tool_args: serde_json::Value,
    pub result: String,
    pub confirmed: bool,
}
```

---

## 4. 程序调用流程

### 4.1 时序图：`magent "检查系统健康状况"`

```mermaid
sequenceDiagram
    actor User
    participant CLI as main.rs / cli.rs
    participant Config as config.rs
    participant Agent as agent/mod.rs
    participant Planner as agent/planner.rs
    participant LLM as llm/mod.rs
    participant Registry as modules/mod.rs
    participant Tool as Tool (impl)
    participant Confirm as tools/confirm.rs
    participant Shell as tools/shell.rs
    participant Hist as history.rs
    participant Fmt as agent/formatter.rs

    User->>CLI: magent "检查系统健康状况"
    CLI->>Config: AppConfig::load()
    Config-->>CLI: AppConfig { provider: OpenAI, ... }
    CLI->>Agent: Agent::new(config)
    CLI->>Agent: agent.run(query, opts)

    Agent->>Planner: build_system_prompt()
    Note over Planner: 收集 Registry 中所有 ToolSchema<br/>构建含工具列表的 system prompt
    Planner-->>Agent: system_prompt

    Agent->>LLM: chat([system_msg, user_msg], tool_schemas)
    Note over LLM: OpenAI / Claude API<br/>Function Calling / Tool Use
    LLM-->>Agent: LlmResponse { tool_calls: [{name:"process_list", args:{}}] }

    Agent->>Registry: find_tool("process_list")
    Registry-->>Agent: &ProcessTool

    Agent->>Tool: is_dangerous()
    Tool-->>Agent: false (进程列表非危险操作)

    Agent->>Tool: execute({})
    Tool->>Shell: execute("ps", ["aux"])
    Shell-->>Tool: CmdOutput { stdout, stderr }
    Tool-->>Agent: ToolOutput { content: "进程列表JSON..." }

    Agent->>LLM: chat([.., tool_result_msg], tool_schemas)
    Note over LLM: LLM 继续推理<br/>可能调用更多工具
    LLM-->>Agent: LlmResponse { tool_calls: [{name:"log_analyzer_fetch", args:{predicate:"error", last:"1h"}}] }

    Agent->>Registry: find_tool("log_analyzer_fetch")
    Registry-->>Agent: &LogAnalyzerTool

    Agent->>Tool: is_dangerous()
    Tool-->>Agent: false

    Agent->>Tool: execute({predicate:"error", last:"1h"})
    Tool->>Shell: execute("log", ["show", "--predicate", "messageType == 16", "--last", "1h"])
    Shell-->>Tool: CmdOutput { stdout: "日志内容..." }
    Tool-->>Agent: ToolOutput { content: "分类后的错误日志..." }

    Agent->>LLM: chat([.., tool_result_msg], tool_schemas)
    Note over LLM: LLM 汇总所有工具结果<br/>生成最终回答
    LLM-->>Agent: LlmResponse { finish_reason: Stop, content: "系统健康状况..." }

    Agent->>Hist: append(HistoryEntry { query, tool_name, result, ... })
    Agent->>Fmt: format_output(llm_content, opts)
    Fmt-->>Agent: formatted output
    Agent-->>CLI: AgentOutput
    CLI-->>User: 🔍 正在扫描系统...<br/>✅ CPU 使用率: 23% — 正常<br/>⚠️ 内存: 87% — 建议清理缓存
```

### 4.2 时序图：`magent init`

```mermaid
sequenceDiagram
    actor User
    participant CLI as main.rs / cli.rs
    participant Config as config.rs
    participant Doctor as doctor.rs

    User->>CLI: magent init
    CLI->>Config: AppConfig::config_dir()
    
    alt ~/.magent/ 不存在
        CLI->>CLI: fs::create_dir_all("~/.magent/")
    end

    CLI->>Doctor: check_macos_version()
    Doctor-->>CLI: "macOS 15.3 (Apple Silicon)"

    CLI->>CLI: dialoguer: "选择默认 LLM 提供商" → OpenAI / Claude
    CLI->>CLI: dialoguer: "输入 API Key" → sk-xxx

    CLI->>Config: AppConfig { provider, api_key, ... }
    CLI->>Config: config.save()
    Config-->>CLI: 配置已保存

    CLI->>Doctor: check_permissions()
    Doctor-->>CLI: "Accessibility: 未授权 / Full Disk Access: 已授权"

    CLI-->>User: ✅ magent 初始化完成！<br/>📁 配置文件: ~/.magent/config.toml<br/>🔑 API Key: 已配置<br/>💡 运行 magent "你的第一个问题" 开始使用
```

### 4.3 时序图：危险操作确认流程

```mermaid
sequenceDiagram
    actor User
    participant Agent as agent/mod.rs
    participant Tool as Tool (impl)
    participant Confirm as tools/confirm.rs

    Agent->>Tool: is_dangerous()
    Tool-->>Agent: true

    Agent->>Confirm: confirm_dangerous(tool_name, args)
    Note over Confirm: 显示: ⚠️ 即将执行: rm -rf ~/.cache<br/>输入 "y" 确认

    alt 用户输入 y
        Confirm-->>Agent: true
        Agent->>Tool: execute(args)
        Tool-->>Agent: ToolOutput
    else 用户拒绝
        Confirm-->>Agent: false
        Agent-->>User: ❌ 操作已取消
    end
```

---

## 5. 任务列表

### T01: 项目基础设施

- **描述**：搭建 Rust 项目骨架，包含所有配置文件、入口文件、CLI 定义、配置管理
- **涉及文件**：`Cargo.toml`, `src/main.rs`, `src/cli.rs`, `src/config.rs`
- **依赖任务**：无
- **优先级**：P0
- **预估复杂度**：M

### T02: LLM 层 + Agent 核心

- **描述**：实现 LlmClient trait、OpenAI/Claude 客户端、通用类型、Agent Loop 编排、Planner、Executor、Formatter
- **涉及文件**：`src/llm/mod.rs`, `src/llm/openai.rs`, `src/llm/claude.rs`, `src/llm/types.rs`, `src/agent/mod.rs`, `src/agent/planner.rs`, `src/agent/executor.rs`, `src/agent/formatter.rs`
- **依赖任务**：T01
- **优先级**：P0
- **预估复杂度**：L

### T03: 工具基础设施 + 模块注册

- **描述**：实现 Tool trait、Module trait、ModuleRegistry、ToolRegistry、Shell 执行器、AppleScript 执行器、危险操作确认
- **涉及文件**：`src/tools/mod.rs`, `src/tools/shell.rs`, `src/tools/applescript.rs`, `src/tools/confirm.rs`, `src/modules/mod.rs`
- **依赖任务**：T01
- **优先级**：P0
- **预估复杂度**：M

### T04: 业务模块实现（A + B + C）

- **描述**：实现三大 MVP 模块及其所有工具：SystemUsage（App 管理+文件操作）、SystemMgmt（进程管理+权限检测）、Troubleshoot（日志分析+智能诊断+修复建议）
- **涉及文件**：`src/modules/system_usage/mod.rs`, `src/modules/system_usage/app_manager.rs`, `src/modules/system_usage/file_ops.rs`, `src/modules/system_mgmt/mod.rs`, `src/modules/system_mgmt/process.rs`, `src/modules/system_mgmt/permissions.rs`, `src/modules/troubleshoot/mod.rs`, `src/modules/troubleshoot/log_analyzer.rs`, `src/modules/troubleshoot/diagnostics.rs`, `src/modules/troubleshoot/repair.rs`
- **依赖任务**：T03
- **优先级**：P0
- **预估复杂度**：L

### T05: 子命令 + 审计日志 + 集成调试

- **描述**：实现 magent init / doctor / config / history 子命令、审计日志模块、Agent Loop 与业务模块的集成联调、端到端测试
- **涉及文件**：`src/history.rs`, `src/doctor.rs`, `src/main.rs`（集成修改）, `src/agent/mod.rs`（集成修改）
- **依赖任务**：T02, T04
- **优先级**：P0
- **预估复杂度**：M

---

## 6. 依赖包列表

### Cargo.toml 完整依赖

```toml
[package]
name = "magent"
version = "0.1.0"
edition = "2021"
description = "AI-powered macOS system management CLI agent"
license = "MIT"
rust-version = "1.75"

[[bin]]
name = "magent"
path = "src/main.rs"

[dependencies]
# CLI
clap = { version = "4.5", features = ["derive", "string"] }

# Async runtime
tokio = { version = "1.40", features = ["full"] }

# HTTP client (LLM API calls)
reqwest = { version = "0.12", features = ["json", "rustls-tls"], default-features = false }

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# Configuration
toml = "0.8"

# Error handling
anyhow = "1.0"
thiserror = "2.0"

# Time
chrono = { version = "0.4", features = ["serde"] }

# Paths
directories = "6.0"

# Terminal UI
console = "0.15"
dialoguer = "0.11"
indicatif = "0.17"

# Async trait
async-trait = "0.1"

[dev-dependencies]
assert_cmd = "2.0"
predicates = "3.1"
tempfile = "3.14"
tokio-test = "0.4"
```

---

## 7. 共享知识（跨文件约定）

### 7.1 错误处理策略

- **应用层**：统一使用 `anyhow::Result<T>` 传播错误，`main.rs` 顶层打印友好错误信息
- **库层**：在 `llm/types.rs` 中定义 `LlmError` enum（使用 `thiserror`），提供结构化错误
- **工具执行**：`ShellExecutor` 捕获 stdout/stderr/exit_code，错误时返回 `ToolOutput { is_error: true }`，不 panic
- **用户可见错误**：通过 `console::style` 红色输出 + `❌` 前缀

### 7.2 日志策略

- **审计日志**：所有工具调用写入 `~/.magent/history.jsonl`（JSONL 格式，追加写入）
- **调试日志**：使用 `eprintln!` + `RUST_LOG` 环境变量控制（MVP 阶段不引入 tracing 框架，保持简单）
- **LLM 对话记录**：不落盘，仅在调试模式下输出到 stderr

### 7.3 命名规范

- **文件名**：`snake_case`（Rust 惯例）
- **struct/enum**：`PascalCase`
- **trait**：`PascalCase`，以能力命名（`Module`, `Tool`, `LlmClient`）
- **方法**：`snake_case`
- **工具名**（LLM 可见）：`模块前缀_动作`，如 `app_list`, `app_install`, `process_kill`, `log_fetch`
- **常量**：`SCREAMING_SNAKE_CASE`

### 7.4 JSON 输出格式

- `--json` 模式下，所有输出统一为：
  ```json
  {
    "success": true,
    "data": { ... },
    "message": "操作描述"
  }
  ```
- 错误时：
  ```json
  {
    "success": false,
    "data": null,
    "message": "错误描述"
  }
  ```

### 7.5 配置文件约定

- 路径：`~/.magent/config.toml`
- API Key 优先读取环境变量（`OPENAI_API_KEY` / `ANTHROPIC_API_KEY`），其次读取配置文件
- 审计日志路径：`~/.magent/history.jsonl`

### 7.6 安全约定

- 所有 `Tool::is_dangerous() == true` 的工具，执行前必须调用 `ConfirmTool`
- `--yes` 标志跳过确认（仅用于脚本模式，需在帮助文档中警告）
- 危险操作列表：删除文件、Kill 进程、卸载应用、修改系统配置、brew uninstall

---

## 8. 任务依赖图

```mermaid
graph TD
    T01[T01: 项目基础设施<br/>Cargo.toml, main.rs, cli.rs, config.rs]
    T02[T02: LLM 层 + Agent 核心<br/>llm/*, agent/*]
    T03[T03: 工具基础设施 + 模块注册<br/>tools/*, modules/mod.rs]
    T04[T04: 业务模块 A+B+C<br/>modules/system_usage/*, system_mgmt/*, troubleshoot/*]
    T05[T05: 子命令 + 审计日志 + 集成<br/>history.rs, doctor.rs, main.rs集成]

    T01 --> T02
    T01 --> T03
    T03 --> T04
    T02 --> T05
    T04 --> T05
```

---

## 9. 待明确事项

| # | 事项 | 当前假设 | 建议解决方式 |
|---|------|---------|------------|
| 1 | OpenAI Function Calling 和 Claude Tool Use 的参数格式差异较大 | 在各自 client 中做格式转换，对外统一用 `ToolSchema` | 实现时需对照两方 API 文档精确适配 |
| 2 | Agent Loop 最大迭代次数 | 默认 10 轮，防止无限循环 | 配置文件中添加 `max_iterations` 字段 |
| 3 | 交互式模式（无参数运行 `magent`）是否在 MVP 范围 | MVP 仅支持单次命令模式 `magent "查询"` | v0.2.0 加入 REPL 交互式循环 |
| 4 | 本地模型（如 Ollama）是否在 MVP 支持 | MVP 仅支持 OpenAI + Claude 云端 API | v1.0.0 加入本地模型支持 |
| 5 | 插件机制的具体接口设计 | MVP 不实现插件，预留 `~/.magent/plugins/` 目录 | v1.0.0 设计插件加载器 |
| 6 | macOS 版本检测的降级策略 | 检测到 < 13.0 时打印警告但允许继续运行 | 实现时对每个命令做版本兼容性检查 |
| 7 | `magent update` 自更新机制 | MVP 不实现，用户通过 Homebrew 更新 | v0.2.0 实现自检更新 |
| 8 | 日志分析中 `log show` 的性能问题（大量日志时极慢） | 默认限制 `--last 1h` + `--style compact` | 工具参数中提供时间范围选项 |
