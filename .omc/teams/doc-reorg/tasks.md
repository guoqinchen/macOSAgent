# 文档重组团队任务列表

## 团队成员

- **Leader**: 任务协调者（主Agent）
- **Worker-1**: 文档分析员
- **Worker-2**: 文档重构员
- **Worker-3**: 开发者文档重构员
- **Verifier**: 质量验证员

## 任务列表

### Task 1: 文档现状分析 [Worker-1]

**状态**: pending
**负责人**: Worker-1

**任务描述**: 
分析项目现有所有文档，生成文档地图，识别冗余内容。

**具体工作**:
1. 扫描项目中所有 .md 文件
2. 分析每个文档的用途和内容
3. 识别重复/冗余内容
4. 生成文档关系图
5. 提出重组建议报告

**输出文件**: `/Users/gq/macOS Agent/.omc/teams/doc-reorg/docs-inventory.md`

---

### Task 2: 重构根目录文档 [Worker-2]

**状态**: pending
**负责人**: Worker-2

**任务描述**:
重组根目录文档，保留必要文件，删除冗余内容。

**具体工作**:
1. 保留 README.md（用户入口）
2. 保留 CLAUDE.md（Claude Code配置）
3. 保留 AGENTS.md（AI Agent配置）
4. 保留 DESIGN.md（设计系统）
5. 保留 CHANGELOG.md（变更日志）
6. 保留 LICENSE（许可证）
7. 删除/归档 CODE_WIKI.md（整合到 docs/）
8. 更新 README.md 内容，添加项目结构说明

**修改文件**:
- /Users/gq/macOS Agent/README.md
- 删除: /Users/gq/macOS Agent/CODE_WIKI.md

---

### Task 3: 重构 docs/ 目录 [Worker-3]

**状态**: pending
**负责人**: Worker-3

**任务描述**:
重构 docs/ 目录，建立清晰的开发者文档结构。

**具体工作**:
1. 创建 docs/index.md（文档目录）
2. 整合 system_design.md 内容到新结构
3. 创建 docs/getting-started.md（快速开始）
4. 创建 docs/architecture.md（架构文档）
5. 创建 docs/modules/ 目录及各模块文档
6. 保留 docs/agents/ 目录（Agent Skills配置）
7. 清理 docs/README.md 或合并到 index.md

**新建文件**:
- /Users/gq/macOS Agent/docs/index.md
- /Users/gq/macOS Agent/docs/getting-started.md
- /Users/gq/macOS Agent/docs/architecture.md

**修改文件**:
- /Users/gq/macOS Agent/docs/system_design.md（合并到 architecture.md）

---

### Task 4: 整合 CODE_WIKI.md [Worker-2]

**状态**: pending
**负责人**: Worker-2

**任务描述**:
将 CODE_WIKI.md 内容整合到 docs/ 目录，保持代码文档完整性。

**具体工作**:
1. 创建 docs/code/ 目录
2. 将 CODE_WIKI.md 重命名为 docs/code/index.md
3. 更新其中的路径引用
4. 更新 docs/index.md 添加代码文档入口

**新建文件**:
- /Users/gq/macOS Agent/docs/code/index.md

---

### Task 5: 质量验证 [Verifier]

**状态**: pending
**负责人**: Verifier

**任务描述**:
验证文档重组结果，确保完整性和一致性。

**验证项目**:
1. 所有重要文档都有正确的位置
2. 文档之间链接正确
3. 没有孤立文档（orphan files）
4. 文档内容无重复
5. README.md 是项目正确入口
6. docs/index.md 是开发者文档入口

---

## 任务依赖关系

```
Task 1 (分析) 
    ↓
Task 2 (根目录重构) ←→ Task 3 (docs重构) 
    ↓                        ↓
Task 4 (整合CODE_WIKI)
    ↓
Task 5 (验证)
```

---

## 重组目标结构

```
macOS Agent/
├── README.md              # 用户入口（保持）
├── CLAUDE.md              # Claude Code配置（保持）
├── AGENTS.md              # AI Agent配置（保持）
├── DESIGN.md              # 设计系统（保持）
├── CHANGELOG.md           # 变更日志（保持）
├── LICENSE                # 许可证（保持）
├── CODE_WIKI.md           # 代码文档（删除，整合到docs/code/）
├── PRD.md                 # 产品需求（保持）
│
├── docs/                  # 开发者文档
│   ├── index.md          # 文档目录（新建）
│   ├── getting-started.md # 快速开始（新建）
│   ├── architecture.md    # 架构文档（新建，整合system_design.md）
│   ├── README.md          # 清理/合并
│   ├── system_design.md  # 合并到architecture.md
│   ├── code/              # 代码文档（新建）
│   │   └── index.md      # 从CODE_WIKI.md整合
│   ├── agents/            # Agent Skills配置（保持）
│   │   ├── issue-tracker.md
│   │   ├── triage-labels.md
│   │   └── domain.md
│   ├── class-diagram.mermaid
│   └── sequence-diagram.mermaid
│
├── magent/                # Rust代码包
│   ├── README.md          # crate说明
│   ├── AGENTS.md          # 内部Agent配置
│   └── src/               # 源代码
│
├── examples/              # 用法示例
│   └── AGENTS.md
│
├── scripts/               # 脚本
│   └── AGENTS.md
│
└── .trae/specs/          # Trae规范文档
    └── magent-spec/
        ├── spec.md
        ├── tasks.md
        └── checklist.md
```

---

## 重组原则

1. **单一职责**: 每份文档有唯一用途
2. **用户分层**: 区分用户文档和开发者文档
3. **清晰导航**: index.md 作为文档入口
4. **内容完整**: 不丢失任何有价值内容
5. **路径规范**: 相对路径引用优先
