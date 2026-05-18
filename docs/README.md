# 文档目录

本目录包含 magent 项目的架构和技术文档。

## 文档列表

| 文档 | 说明 |
|------|------|
| [system_design.md](system_design.md) | 系统架构设计文档，包含架构模式、模块设计、数据结构、技术方案等 |
| [class-diagram.mermaid](class-diagram.mermaid) | 核心类图（Mermaid 格式） |
| [sequence-diagram.mermaid](sequence-diagram.mermaid) | 核心时序图（Mermaid 格式） |

## 相关文档

| 文档 | 位置 | 说明 |
|------|------|------|
| 设计系统 | `../DESIGN.md` | 视觉规范、调色板、组件样式、布局系统 |
| 产品需求 | `../PRD.md` | 功能需求、迭代计划、竞品对比 |
| 落地页原型 | `../index.html` | 可视化原型页面 |
| 源代码 | `../magent/src/` | Rust 源代码 |

## 架构概览

```
magent 采用 Agent Loop 架构：

用户输入 → LLM 意图理解 → 工具选择 → 执行 → 格式化输出
```

详见 [system_design.md](system_design.md) 第一章。
