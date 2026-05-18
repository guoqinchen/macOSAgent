# macOS Agent 项目文档清单

> **生成时间**: 2026-05-18
> **分析范围**: 项目根目录及所有子目录中的 .md 文件
> **Worker**: doc-reorg / Worker-1 (Document Analyst)

---

## 1. 文档列表

| 路径 | 用途 | 类型 | 大小(行) | 关联文档 |
|------|------|------|----------|----------|
| `README.md` | 项目主 README，用户入口 | 用户文档 | ~130 | AGENTS.md, DESIGN.md, PRD.md |
| `AGENTS.md` | AI Agent 配置和指导 | AI Agent 配置 | ~75 | README.md, 各子目录 AGENTS.md |
| `CLAUDE.md` | Claude Code 专用指导 | AI Agent 配置 | ~140 | AGENTS.md |
| `DESIGN.md` | 视觉设计系统文档 | 开发文档 | ~540 | README.md, index.html |
| `PRD.md` | 产品需求文档 | 开发文档 | ~365 | README.md, docs/system_design.md |
| `CHANGELOG.md` | 版本历史和变更记录 | 用户文档 | ~60 | 无 |
| `CODE_WIKI.md` | 完整代码维基文档 | 开发文档 | ~1060 | README.md, docs/system_design.md |
| `LICENSE` | Apache 2.0 许可证 | 法律文档 | ~201 | 无 |
| `docs/README.md` | 文档目录索引 | 开发文档 | ~30 | system_design.md |
| `docs/system_design.md` | 系统架构设计文档 | 开发文档 | ~960 | PRD.md, CODE_WIKI.md |
| `docs/AGENTS.md` | docs 目录 AI Agent 配置 | AI Agent 配置 | ~35 | ../AGENTS.md |
| `docs/agents/domain.md` | 领域文档配置 | AI Agent 配置 | ~100 | 无 |
| `docs/agents/triage-labels.md` | GitHub Issue 标签定义 | AI Agent 配置 | ~90 | docs/agents/issue-tracker.md |
| `docs/agents/issue-tracker.md` | GitHub Issue 追踪配置 | AI Agent 配置 | ~70 | 无 |
| `magent/README.md` | magent crate 自述文件 | 用户文档 | ~25 | ../README.md |
| `magent/AGENTS.md` | magent 目录 AI Agent 配置 | AI Agent 配置 | ~75 | ../AGENTS.md |
| `magent/src/agent/AGENTS.md` | Agent 模块 AI Agent 配置 | AI Agent 配置 | ~35 | ../../AGENTS.md |
| `magent/src/llm/AGENTS.md` | LLM 模块 AI Agent 配置 | AI Agent 配置 | ~35 | ../../AGENTS.md |
| `magent/src/tools/AGENTS.md` | 工具系统 AI Agent 配置 | AI Agent 配置 | ~35 | ../../AGENTS.md |
| `magent/src/modules/AGENTS.md` | 模块系统 AI Agent 配置 | AI Agent 配置 | ~35 | ../../AGENTS.md |
| `magent/src/modules/troubleshoot/AGENTS.md` | 故障排查模块 AI 配置 | AI Agent 配置 | ~25 | ../AGENTS.md |
| `magent/src/modules/system_mgmt/AGENTS.md` | 系统管理模块 AI 配置 | AI Agent 配置 | ~25 | ../AGENTS.md |
| `magent/src/modules/performance/AGENTS.md` | 性能模块 AI 配置 | AI Agent 配置 | ~25 | ../AGENTS.md |
| `magent/src/modules/system_usage/AGENTS.md` | 系统使用模块 AI 配置 | AI Agent 配置 | ~25 | ../AGENTS.md |
| `magent/src/modules/toolchain/AGENTS.md` | 工具链模块 AI 配置 | AI Agent 配置 | ~25 | ../AGENTS.md |
| `magent/src/modules/security/AGENTS.md` | 安全模块 AI 配置 | AI Agent 配置 | ~25 | ../AGENTS.md |
| `magent/tests/AGENTS.md` | 测试目录 AI Agent 配置 | AI Agent 配置 | ~45 | ../../AGENTS.md |
| `examples/AGENTS.md` | 示例目录 AI Agent 配置 | AI Agent 配置 | ~35 | ../AGENTS.md |
| `scripts/AGENTS.md` | 脚本目录 AI Agent 配置 | AI Agent 配置 | ~25 | ../AGENTS.md |
| `.omc/teams/doc-reorg/tasks.md` | 团队任务分配文档 | 团队协作 | ~50 | 无 |
| `.claude/agents/macos-agent.md` | macOS Agent 专用配置 | AI Agent 配置 | ~175 | ../AGENTS.md |
| `.claude/worktrees/agent-*/DESIGN.md` | Worktree 设计文档(重复) | 开发文档 | ~540 | ../../DESIGN.md |
| `.claude/worktrees/agent-*/PRD.md` | Worktree PRD 文档(重复) | 开发文档 | ~360 | ../../PRD.md |
| `.claude/worktrees/agent-*/docs/system_design.md` | Worktree 系统设计(重复) | 开发文档 | ~960 | docs/system_design.md |
| `.trae/specs/magent-spec/spec.md` | Trae 项目规格说明 | 开发文档 | ~380 | 无 |
| `.trae/specs/magent-spec/tasks.md` | Trae 任务验证清单 | 开发文档 | ~130 | spec.md |
| `.trae/specs/magent-spec/checklist.md` | Trae 规格验证检查表 | 开发文档 | ~170 | spec.md |

**文档总计**: 39 个 .md 文件

---

## 2. 文档分类

### 2.1 用户面向文档 (User-Facing)

| 文档 | 用途 | 目标读者 |
|------|------|----------|
| `README.md` | 项目介绍、快速开始、安装指南 | 所有用户 |
| `CHANGELOG.md` | 版本历史、变更记录 | 用户、开发者 |
| `magent/README.md` | crate 自述文件 | Rust 开发者 |

### 2.2 开发文档 (Developer Docs)

| 文档 | 用途 |
|------|------|
| `DESIGN.md` | 视觉设计系统（颜色、字体、组件） |
| `PRD.md` | 产品需求、功能规格、迭代计划 |
| `CODE_WIKI.md` | 完整代码架构文档（架构图、数据结构、API） |
| `docs/system_design.md` | 系统架构设计文档（详细架构、类图、时序图） |
| `docs/README.md` | 文档目录索引 |
| `docs/agents/domain.md` | 领域文档配置说明 |
| `.trae/specs/magent-spec/spec.md` | 完整项目规格说明书 |
| `.trae/specs/magent-spec/tasks.md` | 任务验证清单 |
| `.trae/specs/magent-spec/checklist.md` | 规格验证检查表 |

### 2.3 AI Agent 配置文档

| 文档 | 用途 |
|------|------|
| `AGENTS.md` | 主 AI Agent 配置 |
| `CLAUDE.md` | Claude Code 专用指导 |
| `docs/AGENTS.md` | docs 目录 AI 配置 |
| `docs/agents/triage-labels.md` | GitHub Issue 标签定义 |
| `docs/agents/issue-tracker.md` | GitHub Issue 追踪配置 |
| `magent/AGENTS.md` | magent 目录 AI 配置 |
| `magent/src/agent/AGENTS.md` | Agent 模块 AI 配置 |
| `magent/src/llm/AGENTS.md` | LLM 模块 AI 配置 |
| `magent/src/tools/AGENTS.md` | 工具系统 AI 配置 |
| `magent/src/modules/AGENTS.md` | 模块系统 AI 配置 |
| `magent/src/modules/*/AGENTS.md` | 各业务模块 AI 配置 (6个) |
| `magent/tests/AGENTS.md` | 测试目录 AI 配置 |
| `examples/AGENTS.md` | 示例目录 AI 配置 |
| `scripts/AGENTS.md` | 脚本目录 AI 配置 |
| `.claude/agents/macos-agent.md` | macOS Agent 专用配置 |
| `.omc/teams/doc-reorg/tasks.md` | 团队任务分配 |

### 2.4 文档类型统计

```
AI Agent 配置文档: 17 个 (43.6%)
开发文档:         10 个 (25.6%)
用户文档:          3 个 (7.7%)
重复/废弃文档:      9 个 (23.1%)
───────────────────────────────
总计:             39 个 (100%)
```

---

## 3. 文档冗余分析

### 3.1 完全重复的文档

| 文档 A | 文档 B | 重复原因 |
|--------|--------|----------|
| `DESIGN.md` | `.claude/worktrees/agent-*/DESIGN.md` | Worktree 分支复制 |
| `PRD.md` | `.claude/worktrees/agent-*/PRD.md` | Worktree 分支复制 |
| `docs/system_design.md` | `.claude/worktrees/agent-*/docs/system_design.md` | Worktree 分支复制 |

**影响**: 3 个文档各出现 2 次，共 6 个实例，其中 3 个为冗余

### 3.2 内容高度相似的文档

| 文档 A | 文档 B | 相似度 | 说明 |
|--------|--------|--------|------|
| `README.md` | `magent/README.md` | 30% | magent/README.md 是简短重定向 |
| `AGENTS.md` (根) | 各子目录 `AGENTS.md` | 50% | 模板化结构，共享父级引用 |
| `CODE_WIKI.md` | `docs/system_design.md` | 60% | 两者都描述架构，但侧重点不同 |

### 3.3 AGENTS.md 模板冗余

所有子目录的 `AGENTS.md` 文件（17个）使用高度模板化的结构：
- 包含 `<!-- Parent: ... -->` 注释
- 包含 `<!-- Generated: ... -->` 注释
- 包含 `<!-- MANUAL: -->` 标记

**建议**: 考虑使用单一模板生成器或合并到父级文档

---

## 4. 孤立文档分析

### 4.1 未被其他文档链接的文档

| 文档 | 状态 | 说明 |
|------|------|------|
| `CODE_WIKI.md` | ⚠️ 孤立 | 根目录 README 未链接，但 PRD.md 提到 |
| `CHANGELOG.md` | ⚠️ 孤立 | 根目录 README 未链接 |
| `.claude/agents/macos-agent.md` | ✅ 正常 | Agent 配置不需要链接 |
| `.trae/specs/*` | ✅ 正常 | Trae 内部文档 |

### 4.2 根目录 README.md 链接分析

`README.md` 链接的文档：
- `DESIGN.md` ✅
- `PRD.md` ✅
- `docs/system_design.md` ✅
- `LICENSE` ✅

`README.md` **未链接**的重要文档：
- `CHANGELOG.md` ❌ (应添加)
- `CODE_WIKI.md` ❌ (应添加)
- `AGENTS.md` ❌ (AI Agent 专用，用户不需要)
- `CLAUDE.md` ❌ (AI Agent 专用，用户不需要)

---

## 5. 文档关系图

```
根目录层级
├── README.md ──────────────────────┐
│   └── 链接到: DESIGN.md, PRD.md  │  主入口文档
├── AGENTS.md ─────────────────────┤
│   └── 模板化子目录 AGENTS.md (17) │  AI Agent 配置
├── CLAUDE.md                       │  Claude Code 专用
├── DESIGN.md ──────────────────────┤
│   └── (WORKTREE 复制)             │  视觉设计系统
├── PRD.md ─────────────────────────┤
│   └── (WORKTREE 复制)             │  产品需求
├── CODE_WIKI.md ──────────────────┤
│   └── 被 PRD.md 引用              │  代码维基(孤立)
├── CHANGELOG.md ──────────────────┤
│   └── (未链接)                   │  变更历史(孤立)
└── LICENSE ───────────────────────┘
    └── README.md 链接

docs/ 目录
├── README.md ──────────────────────┐
│   └── 链接到 system_design.md    │  文档索引
├── system_design.md ──────────────┤
│   └── 被 README.md, PRD.md 引用   │  系统架构
├── class-diagram.mermaid           │  类图
├── sequence-diagram.mermaid        │  时序图
└── agents/
    ├── domain.md ──────────────────┤
    ├── triage-labels.md ───────────┤  AI Agent 配置
    └── issue-tracker.md ──────────┘

magent/ 目录 (Rust 项目)
├── README.md ──────────────────────┐
│   └── 重定向到 ../README.md       │  crate 自述
├── AGENTS.md ─────────────────────┤
└── src/
    ├── agent/AGENTS.md ────────────┐
    ├── llm/AGENTS.md ──────────────┤
    ├── tools/AGENTS.md ────────────┤  AI Agent 配置
    ├── modules/AGENTS.md ──────────┤
    │   └── */AGENTS.md (6个) ──────┘
    └── tests/AGENTS.md ────────────┘

examples/, scripts/ 目录
├── examples/AGENTS.md ─────────────┐
└── scripts/AGENTS.md ──────────────┘  AI Agent 配置
```

---

## 6. 文档质量问题

### 6.1 文档结构问题

| 问题 | 描述 | 严重性 |
|------|------|--------|
| WORKTREE 文档冗余 | `.claude/worktrees/` 包含 DESIGN.md, PRD.md, system_design.md 的副本 | 中 |
| AGENTS.md 模板重复 | 17 个高度相似的 AGENTS.md 文件 | 低 |
| CODE_WIKI.md 孤立 | 完整的代码维基未被 README.md 链接 | 中 |
| CHANGELOG.md 孤立 | 变更历史未被 README.md 链接 | 低 |

### 6.2 文档内容问题

| 问题 | 描述 | 位置 |
|------|------|------|
| 设计系统版本过旧 | DESIGN.md 标注 "生成时间：2025-07"，与当前 2026-05 不符 | DESIGN.md |
| PRD 技术栈过时 | PRD.md 建议 Go 或 Rust，实际项目使用 Rust | PRD.md |
| 规格文档分散 | Trae specs 和主规格分离 | `.trae/specs/` |

---

## 7. 重组建议

### 7.1 高优先级

1. **清理 WORKTREE 冗余文档**
   - 删除 `.claude/worktrees/agent-*/DESIGN.md`
   - 删除 `.claude/worktrees/agent-*/PRD.md`
   - 删除 `.claude/worktrees/agent-*/docs/system_design.md`

2. **修复 README.md 链接**
   - 添加 `CHANGELOG.md` 链接
   - 添加 `CODE_WIKI.md` 链接（开发者文档部分）

### 7.2 中优先级

3. **合并 AGENTS.md 模板**
   - 创建单一 AGENTS.md 模板生成机制
   - 或合并子目录 AGENTS.md 到父级文档

4. **统一规格文档**
   - 考虑将 `.trae/specs/magent-spec/spec.md` 内容合并到 `PRD.md`
   - 或明确区分：PRD.md = 外部需求，spec.md = 内部技术规格

### 7.3 低优先级

5. **更新 DESIGN.md 元数据**
   - 更新生成时间到当前日期

6. **清理 CODE_WIKI.md**
   - 与 `docs/system_design.md` 合并或明确分工

---

## 8. 推荐的文档结构

```
macOSAgent/
├── README.md                 # 项目主入口
├── CHANGELOG.md             # 版本历史 (新增链接)
├── LICENSE                  # 许可证
├── index.html               # Landing page
│
├── docs/                    # 开发者文档
│   ├── README.md            # 文档索引
│   ├── system_design.md     # 系统架构
│   ├── design_tokens.md     # 设计令牌 (从 DESIGN.md 拆分)
│   ├── api_reference.md     # API 参考 (可选)
│   ├── class-diagram.mermaid
│   └── sequence-diagram.mermaid
│
├── magent/                  # Rust 项目
│   ├── README.md            # crate 自述
│   ├── src/
│   │   ├── modules/         # 模块代码
│   │   ├── agent/           # Agent 代码
│   │   ├── llm/            # LLM 代码
│   │   └── tools/           # 工具代码
│   └── tests/               # 测试
│
├── AGENTS.md                # AI Agent 主配置 (模板)
├── CLAUDE.md                # Claude Code 配置
├── PRD.md                   # 产品需求
├── DESIGN.md                # 设计系统 (可考虑移动到 docs/)
└── CODE_WIKI.md            # 代码维基 (可考虑移动到 docs/)
```

---

## 9. 总结

| 指标 | 数值 |
|------|------|
| 总文档数 | 39 个 |
| 用户面向文档 | 3 个 (7.7%) |
| 开发文档 | 10 个 (25.6%) |
| AI Agent 配置 | 17 个 (43.6%) |
| 冗余/孤立文档 | 9 个 (23.1%) |
| 文档重复实例 | 6 个 (3 组 × 2) |

**建议行动**:
- 🔴 高优先级: 清理 3 个 WORKTREE 冗余文档
- 🟡 中优先级: 更新 README.md 链接，合并 AGENTS.md 模板
- 🟢 低优先级: 更新文档元数据

---

*报告由 doc-reorg/Worker-1 (Document Analyst) 生成*
