# macOS Agent CLI — 产品需求文档（PRD）

> **版本**：v1.0
> **日期**：2026-05-17
> **状态**：初稿，待评审
> **产品名**：magent（macOS Agent CLI）

---

## 1. 产品概述

### 1.1 一句话定义

**magent** 是一个通过自然语言对话来操作和管理 macOS 系统的命令行智能体工具。

### 1.2 核心价值

- **降低门槛**：用户无需记忆复杂命令，用自然语言描述意图即可完成系统操作
- **提升效率**：日常 macOS 管理任务（清理、监控、配置）从多步操作压缩为一句话
- **智能兜底**：提供故障诊断和修复建议，相当于随身携带一个 macOS 专家

### 1.3 目标用户

| 用户类型 | 典型场景 |
|---------|---------|
| 高级用户 | 深度定制 macOS 环境、自动化工作流 |
| 开发者 | 开发环境管理、Homebrew 维护、性能调优 |
| DevOps / 运维 | 多机器管理、脚本自动化、监控告警 |
| IT 支持 | 远程诊断、配置标准化、批量部署 |

### 1.4 成功指标

- 安装成功率 ≥ 95%（Homebrew 兼容性好）
- 核心功能（系统使用 / 系统管理 / 故障排查 / 性能优化）覆盖率达 100%
- 用户完成任务平均对话轮次 ≤ 2 轮
- Apple Silicon + Intel macOS 13+ 全兼容

---

## 2. 功能需求

### 2.1 六大核心能力模块

#### 模块 A：系统使用（System Usage）

| 功能点 | 描述 | 优先级 |
|-------|------|--------|
| App 管理 | 列出/搜索/安装/卸载 App Store 应用和命令行工具 | P0 |
| 文件操作 | 浏览、搜索、复制、移动、删除文件（含 Trash 支持） | P0 |
| 快捷键自动化 | 查找并执行系统快捷键，一键触发复杂操作 | P1 |
| 剪贴板管理 | 读取、写入、查看剪贴板历史 | P1 |
| 窗口管理 | 列出窗口、调整大小、切换焦点（需 Accessibility 权限） | P1 |

#### 模块 B：系统管理（System Management）

| 功能点 | 描述 | 优先级 |
|-------|------|--------|
| 进程管理 | 列出进程、Kill 进程、查看 CPU/内存占用 | P0 |
| 权限控制 | 检测并引导用户授权必要权限（Automation / Accessibility / Full Disk Access） | P0 |
| 网络配置 | 查看网络状态、IP、DNS、Wi-Fi 密码 | P1 |
| 系统服务 | 列出/启动/停止 LaunchAgents/Daemons | P1 |
| 能源管理 | 查看电池/电源状态、节能器配置 | P2 |

#### 模块 C：故障排查（Troubleshooting）

| 功能点 | 描述 | 优先级 |
|-------|------|--------|
| 日志分析 | 读取并解析系统日志（log show）、应用日志，按错误类型分类 | P0 |
| 智能诊断 | 根据症状推断可能原因（网络慢、内存高、崩溃等） | P0 |
| 修复建议生成 | 针对诊断结果给出修复命令，用户确认后执行 | P0 |
| 历史问题回顾 | 记录本次会话诊断历史，支持回溯 | P1 |

#### 模块 D：性能优化（Performance Optimization）

| 功能点 | 描述 | 优先级 |
|-------|------|--------|
| 内存清理 | 释放内存缓存、列出内存占用最大的进程 | P0 |
| 磁盘分析 | 列出大文件、重复文件、缓存目录占用 | P0 |
| 启动项管理 | 列出/启用/禁用登录项，提升开机速度 | P1 |
| CPU 调优 | 高 CPU 进程识别与优化建议 | P1 |
| Energy Impact | 基于 Energy Impact 优化耗电进程（笔记本场景） | P2 |

#### 模块 E：安全防护（Security）

| 功能点 | 描述 | 优先级 |
|-------|------|--------|
| 隐私审计 | 列出各 App 隐私权限授权状态 | P1 |
| 防火墙状态 | 查看并提示防火墙开启状态 | P1 |
| 最近事件 | 列出系统安全相关事件（登录、sudo、权限提升） | P1 |
| 文件保险箱 | 对指定文件/文件夹加密压缩 | P2 |

#### 模块 F：工具生态（Toolchain）

| 功能点 | 描述 | 优先级 |
|-------|------|--------|
| Homebrew 管理 | 搜索、安装、更新、清理 brew 公式和 cask | P0 |
| 开发环境配置 | 一键配置 Node/Python/Go/Rust 等开发环境 | P1 |
| CLI 工具链 | 快速安装常用 CLI 工具（jq、fd、ripgrep、fzf 等） | P1 |
| 软件更新 | 检测并提示系统/应用可更新项 | P1 |

---

## 3. 非功能性需求

### 3.1 兼容性

| 项目 | 要求 |
|------|------|
| macOS 版本 | macOS 13.0+（Ventura 及以上） |
| CPU 架构 | Apple Silicon（arm64）+ Intel（x86_64）通用二进制 |
| 壳层兼容 | 支持 zsh、bash、fish；默认使用用户当前登录 shell |

### 3.2 性能

| 指标 | 目标 |
|------|------|
| 首次启动时间（冷启动） | ≤ 2 秒 |
| 单次命令响应时间 | ≤ 5 秒（不含网络操作） |
| 内存占用（空闲） | ≤ 100MB |
| 磁盘占用（安装后） | ≤ 50MB |

### 3.3 安全与隐私

- **最小权限原则**：默认不请求任何特殊权限，按需引导用户单独授权
- **本地优先**：所有操作在本地执行，不强制联网，数据不外传
- **可观测性**：所有危险操作（删除文件、Kill 进程等）必须二次确认
- **审计日志**：所有执行的命令写入 `~/.magent/history.jsonl`，支持用户查看和导出

### 3.4 可维护性

- **模块化设计**：每个能力模块独立实现，便于单独测试和迭代
- **命令可管道**：magent 输出支持 `--json` 格式，可接入其他 CLI 工具
- **插件机制**：支持第三方插件扩展（插件目录 `~/.magent/plugins/`）

---

## 4. 命令行接口设计

### 4.1 核心命令

```bash
# 交互式对话（默认模式）
magent

# 单次命令模式
magent "检查系统健康状况"
magent "清理内存"

# 带选项
magent "检查磁盘空间" --json          # JSON 输出
magent "安装 node" --yes              # 自动确认
magent "查看进程" --limit 20          # 限制输出数量

# 子命令
magent init                            # 初始化配置
magent update                          # 更新自身
magent config                          # 打开配置文件
magent history                         # 查看命令历史
magent doctor                          # 运行环境诊断
magent --version                       # 版本信息
magent --help                          # 帮助信息
```

### 4.2 输出格式

```bash
# 默认：友好格式化输出
$ magent "检查系统健康状况"
🔍 正在扫描系统...
✅ CPU 使用率: 23% — 正常
⚠️ 内存: 87% — 建议清理缓存
✅ 磁盘: 142GB/512GB 可用 — 正常

💡 建议: 运行 `magent optimize --memory` 释放 2.4GB 内存

# JSON 模式（管道/脚本场景）
$ magent "检查系统健康状况" --json
{
  "cpu": { "usage": 23, "status": "ok" },
  "memory": { "usage": 87, "status": "warning", "suggestion": "magent optimize --memory" },
  "disk": { "free": 152, "total": 512, "status": "ok" },
  "suggestions": ["magent optimize --memory"]
}
```

---

## 5. 技术方案建议

### 5.1 技术栈

| 层级 | 技术选型 | 说明 |
|------|---------|------|
| 核心语言 | **Go** 或 **Rust** | 编译型，单二进制分发，跨平台兼容好 |
| LLM 集成 | OpenAI API / Claude API / 本地模型 | 通过环境变量配置 API Key |
| macOS 原生调用 | AppleScript / Swift / CLI 工具（system_profiler、diskutil 等） | 优先使用系统自带工具 |
| 配置存储 | TOML 配置文件 `~/.magent/config.toml` | 简单直观，用户易修改 |
| 命令历史 | JSONL 文件 `~/.magent/history.jsonl` | 追加写入，支持 tail |

### 5.2 项目结构建议

```
magent/
├── cmd/
│   └── magent/
│       └── main.go          # 入口
├── internal/
│   ├── agent/               # 核心 Agent 逻辑
│   │   ├── planner.go       # 任务拆解
│   │   ├── executor.go      # 命令执行
│   │   └── response.go      # 响应格式化
│   ├── modules/             # 六大能力模块
│   │   ├── system/          # 系统使用
│   │   ├── management/      # 系统管理
│   │   ├── troubleshoot/     # 故障排查
│   │   ├── optimize/        # 性能优化
│   │   ├── security/        # 安全防护
│   │   └── toolchain/       # 工具生态
│   ├── llm/                 # LLM 接口封装
│   └── config/              # 配置管理
├── pkg/
│   └── utils/               # 工具函数
├── scripts/
│   └── install.sh           # Homebrew 安装脚本
└── README.md
```

### 5.3 Homebrew 分发

```ruby
# Formula: brew install --formula magent
class Magent < Formula
  desc "AI-powered macOS system management CLI"
  homepage "https://github.com/yourname/magent"
  url "https://github.com/yourname/magent/releases/download/v0.1.0/magent_0.1.0_macOS_universal.tar.gz"
  sha256 "..."
  version "0.1.0"
  universal_binary

  def install
    bin.install "magent"
  end

  test do
    system "#{bin}/magent", "--version"
  end
end
```

---

## 6. 用户体验设计

### 6.1 首次使用流程

```
1. 用户执行 brew install magent
2. 执行 magent init
   → 检测 Apple Silicon / Intel，下载对应二进制
   → 检测 zsh/bash/fish，配置 shell 补全
   → 创建 ~/.magent/config.toml（可填入 API Key）
3. 执行 magent "你的第一个问题"
   → 若无 API Key，提示用户配置 OPENAI_API_KEY 或 ANTHROPIC_API_KEY
```

### 6.2 权限引导

| 权限 | 触发时机 | 引导方式 |
|------|---------|---------|
| Accessibility | 窗口管理功能首次使用时 | 系统弹窗引导，手动勾选 |
| Full Disk Access | 查看其他用户文件夹时 | 系统弹窗引导 |
| Automation | 控制其他 App 时 | macOS 标准权限对话框 |

### 6.3 危险操作确认

```bash
# 执行以下操作前必须二次确认
- 删除文件（rm / 清空 Trash）
- Kill 进程（kill -9）
- 卸载应用
- 修改系统关键配置（防火墙、启动项）
- 执行 brew uninstall

# 确认方式：显示将要执行的命令 → 用户输入 y 确认
⚠️ 即将执行: rm -rf ~/.cache
输入 "y" 确认：
```

---

## 7. 迭代计划

### MVP（v0.1.0）— 交付目标

- [ ] 基础 CLI 框架（命令解析、帮助信息、子命令）
- [ ] LLM 接口封装（OpenAI + Claude 双支持）
- [ ] 模块 A（系统使用）：App 管理、文件操作
- [ ] 模块 B（系统管理）：进程管理、权限检测
- [ ] 模块 C（故障排查）：日志分析、智能诊断、修复建议
- [ ] Homebrew 分发
- [ ] Shell 补全（zsh/bash）

### v0.2.0

- [ ] 模块 D（性能优化）：内存清理、磁盘分析、启动项管理
- [ ] 模块 F（工具生态）：Homebrew 完整管理
- [ ] `--json` 输出管道支持
- [ ] 命令历史记录

### v1.0.0

- [ ] 模块 E（安全防护）
- [ ] 插件机制
- [ ] 本地模型支持（LLM 本地部署场景）
- [ ] 完整测试覆盖

---

## 8. 竞品对比

| 特性 | magent | MacGPT | AppleScript | Chef |
|------|--------|--------|-------------|------|
| 自然语言交互 | ✅ | ✅ | ❌ | ❌ |
| macOS 原生集成 | ✅ | ❌ | ✅ | ❌ |
| CLI-first | ✅ | ❌ | ❌ | ✅ |
| Homebrew 分发 | ✅ | ❌ | ❌ | ❌ |
| 本地执行（不依赖云） | ✅（可选） | ❌ | ✅ | ✅ |
| 故障诊断能力 | ✅ | ❌ | ❌ | ❌ |

---

## 9. 风险与对策

| 风险 | 影响 | 对策 |
|------|------|------|
| LLM API 成本不可控 | 用户担忧费用 | 提供本地模型选项，支持模型切换 |
| 权限过度申请 | 用户不信任 | 最小权限引导，明确告知用途 |
| 系统命令执行风险 | 误操作破坏系统 | 所有危险操作强制二次确认，日志可查 |
| macOS 版本兼容性 | 某些命令在旧版不存在 | 版本检测，降级提示 |
| Homebrew 审核拒绝 | 分发受阻 | 提前与 maintainer 沟通，提供完整测试用例 |

---

## 10. 设计资产

| 资产 | 路径 |
|------|------|
| 落地页原型 | `index.html` |
| 设计系统文档 | `DESIGN.md` |
| 架构文档 | `docs/system_design.md` |
| 类图 | `docs/class-diagram.mermaid` |
| 时序图 | `docs/sequence-diagram.mermaid` |
| 安装脚本 | `scripts/install.sh` |
| 用法示例 | `examples/` |

核心设计原则（参考 DESIGN.md）：

- 暗色优先（#0A0A0B 背景）
- Cyan（#00C9FF）+ Purple（#7B61FF）双 Accent
- Terminal 原生美学：等宽字体、代码绿高亮、macOS 三色圆点标题栏
- Inter（正文）+ JetBrains Mono（代码）字体体系
- Glow > Shadow 深度体系

---

*文档由设计原型专家团生成，基于 v1.0 原型推断整理，待产品评审后迭代更新。*
