# 文档清单 / Documentation Inventory

> 本文档记录项目中所有 Markdown 文档的位置和用途

---

## 根目录文档 (Root)

| 文件 | 用途 | 状态 |
|------|------|------|
| `README.md` | 项目概览、安装指南、快速开始 | ✅ 活跃 |
| `DEPLOYMENT.md` | **部署指南** — 完整的安装、配置、卸载指南（中文） | ✅ 新增 |
| `AGENTS.md` | AI 助手指南（给 AI Agent 看的项目说明） | ✅ 活跃 |
| `DESIGN.md` | 设计系统文档（视觉规范、组件样式） | ✅ 活跃 |
| `PRD.md` | 产品需求文档（功能需求、竞品对比） | ✅ 活跃 |
| `CHANGELOG.md` | 版本变更历史 | ✅ 活跃 |
| `CODE_WIKI.md` | ~~代码 Wiki~~ | ❌ 已迁移至 `docs/code/index.md` |

---

## 开发文档 (`docs/`)

| 文件 | 用途 | 状态 |
|------|------|------|
| `docs/README.md` | 开发者文档入口和导航 | ✅ 活跃 |
| `docs/system_design.md` | 系统架构设计文档 | ✅ 活跃 |
| `docs/class-diagram.mermaid` | 类图（Mermaid 格式） | ✅ 活跃 |
| `docs/sequence-diagram.mermaid` | 时序图（Mermaid 格式） | ✅ 活跃 |
| `docs/AGENTS.md` | AI Agent 专用文档指南 | ✅ 活跃 |

### 代码文档 (`docs/code/`)

| 文件 | 用途 | 状态 |
|------|------|------|
| `docs/code/index.md` | 完整代码 Wiki（含架构、模块、API 参考） | ✅ 新增 |
| `docs/code/` | **Worker-2** 从根目录 `CODE_WIKI.md` 迁移至此 | 2026-05-18 |

### Agent 领域文档 (`docs/agents/`)

| 文件 | 用途 | 状态 |
|------|------|------|
| `docs/agents/domain.md` | Agent 领域模型定义 | ✅ 活跃 |
| `docs/agents/issue-tracker.md` | Issue 处理流程 | ✅ 活跃 |
| `docs/agents/triage-labels.md` | Issue 分类标签系统 | ✅ 活跃 |

---

## 源代码文档 (`magent/src/`)

> 详见 `docs/code/index.md`

---

## 最近更新

| 日期 | 操作 | 执行者 |
|------|------|--------|
| 2026-05-19 | 创建 `DEPLOYMENT.md` 部署指南文档 | AI Agent |
| 2026-05-19 | 更新 `README.md` 和 `docs/README.md` 添加部署文档链接 | AI Agent |
| 2026-05-19 | 更新本文档添加部署文档条目 | AI Agent |
| 2026-05-18 | 将 `CODE_WIKI.md` 从根目录迁移至 `docs/code/index.md` | Worker-2 |
| 2026-05-18 | 更新 `README.md` 添加文档链接和项目结构说明 | Worker-2 |
| 2026-05-18 | 创建本文档 | Worker-2 |

---

## 文档组织原则

1. **面向用户的文档** → 根目录（如 `README.md`, `DESIGN.md`, `PRD.md`）
2. **面向开发者的文档** → `docs/` 目录
3. **AI Agent 专用指南** → `AGENTS.md` 或 `docs/AGENTS.md`
4. **代码参考文档** → `docs/code/`
5. **过时文档处理** → 标记 `❌ 已废弃` 或 `🔴 待删除`，勿直接删除

---

*最后更新：2026-05-18*
