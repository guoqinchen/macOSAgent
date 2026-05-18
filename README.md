# magent — AI-Powered macOS System Management CLI

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.75+-orange.svg)](https://www.rust-lang.org)

> 通过自然语言对话来操作和管理 macOS 系统的命令行智能体工具

---

## ✨ 特性

- **自然语言交互** — 无需记忆复杂命令，用自然语言描述意图即可完成系统操作
- **六大能力模块** — 系统使用 / 系统管理 / 故障排查 / 性能优化 / 安全防护 / 工具生态
- **LLM 双后端** — 支持 OpenAI Function Calling + Claude Tool Use
- **安全优先** — Shell 注入防护、危险路径校验、操作二次确认、完整审计日志
- **开箱即用** — Homebrew 一键安装，零配置体验

---

## 📦 安装

### 方式一：Homebrew（推荐）

```bash
brew tap guoqinchen/magent
brew install magent
```

### 方式二：从源码编译

```bash
# 克隆仓库
git clone https://github.com/guoqinchen/macOSAgent.git
cd macOSAgent

# 运行安装脚本
bash scripts/install.sh
```

---

## 🚀 快速开始

### 1. 初始化配置

```bash
magent init
```

首次运行会引导你选择 LLM 提供商（OpenAI / Claude）并配置 API Key。

### 2. 开始使用

```bash
# 检查系统健康状况
magent "检查系统健康状况"

# 清理内存
magent "清理内存"

# 查看进程
magent "查看进程" --limit 20

# 故障诊断
magent "诊断网络连接问题"
```

### 3. 输出格式

默认输出友好格式化结果，支持 JSON 格式便于脚本集成：

```bash
magent "检查磁盘空间" --json
```

---

## 📁 项目结构

```
macOSAgent/
├── README.md              # 本文件 - 项目概览
├── DESIGN.md              # 设计系统文档
├── PRD.md                 # 产品需求文档
├── AGENTS.md              # AI 助手指南
├── docs/                  # 开发文档
│   ├── README.md          # 开发者文档入口
│   ├── code/              # 代码文档
│   │   └── index.md       # 完整代码 Wiki
│   ├── system_design.md   # 系统架构设计
│   ├── class-diagram.mermaid
│   └── sequence-diagram.mermaid
├── scripts/               # 安装脚本
│   └── install.sh
├── examples/              # 用法示例
│   ├── basic-usage.sh
│   └── config.toml
└── magent/                # Rust 源代码
    ├── src/               # 源代码
    └── tests/             # 集成测试
```

---

## 🛠️ 完整功能

| 模块 | 功能 |
|------|------|
| **A - 系统使用** | App 管理、文件操作（浏览/搜索/复制/移动/删除） |
| **B - 系统管理** | 进程管理、权限检测 |
| **C - 故障排查** | 日志分析、智能诊断、修复建议 |
| **D - 性能优化** | 内存清理、磁盘分析、启动项管理 |
| **F - 工具生态** | Homebrew 管理、开发环境配置、CLI 工具 |

详见 [PRD.md](PRD.md)。

---

## 📚 文档

- [部署指南](DEPLOYMENT.md) — 完整的安装、配置、卸载指南（必读）
- [开发者文档](docs/README.md) — 文档索引和快速导航
- [代码文档](docs/code/index.md) — 完整代码结构、模块详解、API 参考
- [设计系统](DESIGN.md) — 视觉规范、调色板、组件样式
- [产品需求](PRD.md) — 功能需求、迭代计划、竞品对比
- [系统架构](docs/system_design.md) — 架构设计、模块设计、技术方案

---

## 📄 许可证

本项目基于 MIT 许可证开源。详见 [LICENSE](LICENSE) 文件。

---

## 🔗 相关链接

- GitHub 仓库：https://github.com/guoqinchen/macOSAgent
- 问题反馈：https://github.com/guoqinchen/macOSAgent/issues
