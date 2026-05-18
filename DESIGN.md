# DESIGN.md — macOS Agent CLI

> 设计系统基座：Warp × Linear 混合体系
> 视觉方向：Tech Utility（技术工具感）
> 生成时间：2025-07

---

## 0. 设计系统推荐

### 候选方案对比

| 方案 | 设计系统 | 匹配度 | 特征 | 适合原因 |
|------|---------|--------|------|---------|
| A | **Warp × Linear（混合）** | ★★★★★ | Terminal 暗色美学 + 现代 SaaS 仪表盘精致度；深色底、霓虹 Accent、等宽代码区、精确排版 | 产品本身是 CLI 工具，Warp 提供 Terminal 视觉基因；Linear 提供 Landing Page 的现代感和排版精确度；两者的暗色方案与用户色彩建议完全对齐 |
| B | Vercel | ★★★★☆ | 极简暗色、大量留白、monospace 标题、克制的单色 Accent | Vercel 的"少即是多"哲学与开发者工具天然契合，但其极简风格缺少 Terminal 交互演示区所需的代码高亮丰富度 |
| C | Cursor | ★★★☆☆ | AI-native 编辑器风格、深色主题、侧边栏信息密度高 | 同属 AI 开发者工具场景，但更偏 IDE 布局而非 Landing Page 展示型页面，且调性偏冷硬少亲和力 |

### 最终选择

**方案 A：Warp × Linear 混合体系**

理由：
1. Warp 的 Terminal 美学直接匹配产品 CLI 本质——深色背景、等宽字体、代码绿高亮
2. Linear 的 SaaS 精致度提供 Landing Page 所需的现代感和排版层级
3. 两者共享暗色优先哲学，融合无冲突
4. 用户指定的色彩方案（#0D0D0F + #00C9FF + #7B61FF + #00FF88）与 Warp/Linear 暗色体系天然一致

---

## 1. Visual Theme（视觉主题）

**Philosophy**: 让 AI 成为你的 macOS 专家——Terminal 的精确 × Dashboard 的优雅
**Direction**: Dark-first, terminal-native, data-dense, precision-crafted
**Personality**: Confident, technical, precise, subtly electric
**Reference**: Warp Terminal + Linear Dashboard + Vercel CLI aesthetic

### 核心视觉原则

1. **暗色优先**：所有页面以深色为默认，减少视觉疲劳，突出代码和交互元素
2. **Terminal 原生**：代码区和命令演示区复刻真实终端体验，等宽字体 + 语法高亮
3. **霓虹 Accent**：青蓝/紫双 Accent 系统，在深色底上制造电光焦点
4. **信息密度**：紧凑但不拥挤，每个像素都有意图
5. **精确排版**：Inter 的几何精度 + JetBrains Mono 的代码可读性

---

## 2. Color Palette（调色板）

### Background Layer（背景层）

| Token | HEX | OKLCh | Usage |
|-------|-----|-------|-------|
| `--color-bg-base` | #0A0A0B | oklch(12% 0.005 260) | 页面最底层背景 |
| `--color-bg-surface` | #111113 | oklch(15% 0.005 260) | 卡片/区块背景 |
| `--color-bg-elevated` | #18181B | oklch(18% 0.006 260) | 浮层、弹出面板背景 |
| `--color-bg-subtle` | #1E1E22 | oklch(21% 0.007 260) | 代码块内背景、嵌套区块 |
| `--color-bg-hover` | #27272A | oklch(25% 0.007 260) | 悬停状态背景 |
| `--color-bg-active` | #2E2E33 | oklch(28% 0.008 260) | 活跃/选中状态背景 |

### Foreground / Text（前景文本）

| Token | HEX | OKLCh | Usage |
|-------|-----|-------|-------|
| `--color-text-primary` | #F0F0F3 | oklch(95% 0.005 260) | 主标题、重要正文 |
| `--color-text-secondary` | #A1A1AA | oklch(70% 0.010 260) | 次要文本、描述、说明 |
| `--color-text-tertiary` | #71717A | oklch(53% 0.012 260) | 辅助文本、时间戳、元数据 |
| `--color-text-muted` | #52525B | oklch(40% 0.012 260) | 禁用文本、占位符 |
| `--color-text-inverse` | #0A0A0B | oklch(12% 0.005 260) | 深色文本（用于浅色 Accent 按钮上） |

### Accent（强调色）

| Token | HEX | OKLCh | Usage |
|-------|-----|-------|-------|
| `--color-accent-cyan` | #00C9FF | oklch(75% 0.18 210) | 主 Accent：CTA、链接、关键高亮 |
| `--color-accent-cyan-hover` | #33D4FF | oklch(80% 0.17 210) | Cyan 悬停态 |
| `--color-accent-cyan-muted` | rgba(0,201,255,0.15) | — | Cyan 柔和背景、标签底色 |
| `--color-accent-purple` | #7B61FF | oklch(58% 0.20 290) | 辅 Accent：次要 CTA、渐变终点 |
| `--color-accent-purple-hover` | #9580FF | oklch(65% 0.19 290) | Purple 悬停态 |
| `--color-accent-purple-muted` | rgba(123,97,255,0.15) | — | Purple 柔和背景 |

### Code Highlight（代码高亮色）

| Token | HEX | Usage |
|-------|-----|-------|
| `--color-code-green` | #00FF88 | 成功输出、命令提示符、关键代码高亮 |
| `--color-code-green-muted` | rgba(0,255,136,0.12) | 代码行高亮背景 |
| `--color-code-yellow` | #FFD866 | 字符串、警告信息 |
| `--color-code-red` | #FF6B6B | 错误输出、删除标记 |
| `--color-code-orange` | #FF9F43 | 数字、参数 |
| `--color-code-comment` | #6A9955 | 代码注释 |
| `--color-code-keyword` | #C586C0 | 关键字（if, for, return） |
| `--color-code-function` | #DCDCAA | 函数名 |
| `--color-code-string` | #CE9178 | 字符串值 |
| `--color-code-variable` | #9CDCFE | 变量名 |

### Border / Divider（边框分割线）

| Token | HEX | Usage |
|-------|-----|-------|
| `--color-border-default` | rgba(255,255,255,0.08) | 默认边框、分割线 |
| `--color-border-subtle` | rgba(255,255,255,0.04) | 极细分割线 |
| `--color-border-strong` | rgba(255,255,255,0.15) | 强调边框、输入框聚焦 |
| `--color-border-accent` | rgba(0,201,255,0.40) | Accent 色边框、聚焦环 |

### Semantic（语义色）

| Token | HEX | Usage |
|-------|-----|-------|
| `--color-success` | #00FF88 | 成功、完成 |
| `--color-warning` | #FFD866 | 警告、注意 |
| `--color-danger` | #FF6B6B | 错误、危险操作 |
| `--color-info` | #00C9FF | 信息提示 |

### Gradient（渐变）

| Token | CSS Value | Usage |
|-------|-----------|-------|
| `--gradient-accent` | linear-gradient(135deg, #00C9FF 0%, #7B61FF 100%) | 主 CTA、Hero 装饰、品牌渐变 |
| `--gradient-accent-hover` | linear-gradient(135deg, #33D4FF 0%, #9580FF 100%) | 渐变悬停态 |
| `--gradient-hero-glow` | radial-gradient(ellipse at 50% 0%, rgba(0,201,255,0.12) 0%, transparent 60%) | Hero 区域顶部辉光 |
| `--gradient-terminal-glow` | radial-gradient(ellipse at 50% 100%, rgba(0,255,136,0.08) 0%, transparent 50%) | Terminal 演示区底部辉光 |

---

## 3. Typography（排版）

### Font Stacks

```
--font-heading: 'Inter', -apple-system, 'SF Pro Display', 'Segoe UI', Roboto, sans-serif;
--font-body: 'Inter', -apple-system, 'SF Pro Text', 'Segoe UI', Roboto, sans-serif;
--font-mono: 'JetBrains Mono', 'Fira Code', 'SF Mono', 'Cascadia Code', 'Menlo', monospace;
```

### Scale

| Level | Size | rem | Weight | Line-height | Letter-spacing | Usage |
|-------|------|-----|--------|-------------|----------------|-------|
| Display | 56px | 3.5rem | 800 | 1.05 | -0.03em | Hero 主标题 |
| H1 | 40px | 2.5rem | 700 | 1.15 | -0.02em | 区块大标题 |
| H2 | 28px | 1.75rem | 600 | 1.25 | -0.01em | 功能区标题 |
| H3 | 22px | 1.375rem | 600 | 1.35 | 0 | 子标题 |
| H4 | 18px | 1.125rem | 500 | 1.40 | 0 | 小节标题 |
| Body | 16px | 1rem | 400 | 1.65 | 0 | 正文段落 |
| Body-sm | 14px | 0.875rem | 400 | 1.55 | 0 | 辅助说明 |
| Caption | 13px | 0.8125rem | 400 | 1.45 | 0.01em | 标签、时间戳 |
| Overline | 11px | 0.6875rem | 600 | 1.30 | 0.08em | 分类标签（全大写） |
| Code | 14px | 0.875rem | 400 | 1.70 | 0 | 代码正文 |
| Code-sm | 13px | 0.8125rem | 400 | 1.65 | 0 | 行内代码、Terminal 输出 |

### 排版规则

- Hero 标题（Display）使用 Inter 800 weight，营造视觉冲击
- 所有标题使用 `font-feature-settings: "cv02", "cv03", "cv04", "cv11"` 启用 Inter 替代字形
- 代码区统一使用 JetBrains Mono，行高 1.7 保证可读性
- 中文正文 fallback 至系统字体（SF Pro / PingFang SC）

---

## 4. Component Styles（组件样式）

### Button（按钮）

**Primary（渐变 CTA）**
- Background: `var(--gradient-accent)`
- Text: `#FFFFFF`, weight 600
- Border-radius: `var(--radius-md)` (8px)
- Padding: `12px 28px`
- Hover: `var(--gradient-accent-hover)`, 微上移 `translateY(-1px)`, shadow `0 4px 20px rgba(0,201,255,0.3)`
- Active: `translateY(0)`, shadow 收缩

**Secondary（描边按钮）**
- Background: `transparent`
- Text: `var(--color-accent-cyan)`
- Border: `1px solid var(--color-border-accent)`
- Border-radius: `var(--radius-md)` (8px)
- Padding: `12px 28px`
- Hover: Background `var(--color-accent-cyan-muted)`, border solidifies

**Ghost（幽灵按钮）**
- Background: `transparent`
- Text: `var(--color-text-secondary)`
- Border: none
- Padding: `8px 16px`
- Hover: Text `var(--color-text-primary)`, background `var(--color-bg-hover)`

**Terminal Install（安装命令按钮）**
- Background: `var(--color-bg-subtle)`
- Text: `var(--color-code-green)`, font-family `var(--font-mono)`
- Border: `1px solid var(--color-border-default)`
- Border-radius: `var(--radius-md)` (8px)
- Padding: `10px 20px`
- 右侧附带 Copy 图标按钮

### Card（卡片）

**功能卡片**
- Background: `var(--color-bg-surface)`
- Border: `1px solid var(--color-border-default)`
- Border-radius: `var(--radius-lg)` (12px)
- Padding: `24px`
- Hover: Border `var(--color-border-strong)`, 微 Glow `0 0 20px rgba(0,201,255,0.06)`
- 图标区: 40×40px 圆角方块，背景 `var(--color-accent-cyan-muted)`

**Terminal 窗口卡片**
- Background: `var(--color-bg-base)`
- Border: `1px solid var(--color-border-default)`
- Border-radius: `var(--radius-lg)` (12px)
- 顶部标题栏: 高度 36px，背景 `var(--color-bg-elevated)`
  - 三色圆点: `#FF5F57` `#FEBC2E` `#28C840`，尺寸 12px，间距 8px
  - 标题文本: `var(--color-text-tertiary)`, font-size 13px, font-family `var(--font-mono)`
- 内容区: padding `20px 24px`，背景 `var(--color-bg-base)`
- 滚动条: 自定义暗色滚动条，宽度 6px

### Code Block（代码块）

- Background: `var(--color-bg-base)`
- Font-family: `var(--font-mono)`
- Font-size: `var(--code)` (14px)
- Line-height: 1.7
- Padding: `16px 20px`
- Border-radius: `var(--radius-md)` (8px)
- 行号: `var(--color-text-muted)`, 右侧 padding `16px`
- 语法高亮: 使用 `--color-code-*` 系列 token
- 当前行高亮: `var(--color-code-green-muted)` 背景条
- 复制按钮: 右上角 Ghost 按钮

### Input（输入框）

- Height: 40px
- Background: `var(--color-bg-surface)`
- Border: `1px solid var(--color-border-default)`
- Border-radius: `var(--radius-md)` (8px)
- Padding: `0 12px`
- Focus: Border `var(--color-border-accent)`, box-shadow `0 0 0 3px rgba(0,201,255,0.12)`
- Placeholder: `var(--color-text-muted)`, font-family `var(--font-mono)`

### Badge / Tag（标签）

- Background: `var(--color-accent-cyan-muted)`
- Text: `var(--color-accent-cyan)`, font-size 12px, weight 500
- Border-radius: `var(--radius-full)` (9999px)
- Padding: `4px 10px`
- 变体: `.badge-purple` 使用 purple muted 系列

### Navigation（导航）

- Type: 顶部固定导航栏
- Height: 64px
- Background: `rgba(10,10,11,0.85)` + `backdrop-filter: blur(12px)`
- Border-bottom: `1px solid var(--color-border-subtle)`
- Logo: 左侧，高度 28px
- 链接: `var(--color-text-secondary)`, hover `var(--color-text-primary)`
- CTA 按钮: 右侧，Primary 按钮

---

## 5. Layout（布局）

### Grid

- Container max-width: `1200px`
- Columns: 12 列（桌面端）/ 4 列（移动端）
- Gutter: `24px`

### Section Structure

```
Hero              → 全宽，min-height 85vh
Features Grid     → 3×2 网格，gap 24px
Terminal Demo     → 全宽，最大宽度 960px 居中
Quick Start      → 居中，最大宽度 720px
Footer           → 全宽
```

### Spacing Scale

| Token | Value | Usage |
|-------|-------|-------|
| `--space-1` | 4px | 极小间距（图标与文字） |
| `--space-2` | 8px | 紧凑间距（同组元素） |
| `--space-3` | 12px | 小间距（标签间） |
| `--space-4` | 16px | 默认间距 |
| `--space-5` | 20px | 元素间距 |
| `--space-6` | 24px | 区块内 padding |
| `--space-8` | 32px | 区块间间距 |
| `--space-10` | 40px | 大区块间距 |
| `--space-12` | 48px | 区块分隔 |
| `--space-16` | 64px | Section 间距 |
| `--space-20` | 80px | 大 Section 间距 |
| `--space-24` | 96px | Hero 上下间距 |

---

## 6. Depth & Elevation（深度与层级）

### Shadow / Glow

| Level | Value | Usage |
|-------|-------|-------|
| None | `none` | 默认平面 |
| Subtle | `0 1px 2px rgba(0,0,0,0.3)` | 微浮起 |
| Raised | `0 4px 12px rgba(0,0,0,0.4)` | 卡片悬停 |
| Floating | `0 8px 24px rgba(0,0,0,0.5)` | 弹出面板 |
| Overlay | `0 16px 48px rgba(0,0,0,0.6)` | 模态框 |
| Glow-cyan | `0 0 20px rgba(0,201,255,0.15)` | Cyan 辉光效果 |
| Glow-purple | `0 0 20px rgba(123,97,255,0.15)` | Purple 辉光效果 |
| Glow-green | `0 0 20px rgba(0,255,136,0.10)` | 成功/代码辉光 |

### Z-index Scale

| Token | Value | Usage |
|-------|-------|-------|
| `--z-base` | 0 | 默认内容 |
| `--z-sticky` | 100 | 粘性导航 |
| `--z-dropdown` | 200 | 下拉菜单 |
| `--z-overlay` | 300 | 遮罩层 |
| `--z-modal` | 400 | 模态框 |
| `--z-toast` | 500 | 通知 |

### Border Radius Scale

| Token | Value | Usage |
|-------|-------|-------|
| `--radius-sm` | 4px | 小元素（Badge 圆角） |
| `--radius-md` | 8px | 按钮、输入框 |
| `--radius-lg` | 12px | 卡片、代码块 |
| `--radius-xl` | 16px | 大面板 |
| `--radius-2xl` | 20px | Terminal 窗口 |
| `--radius-full` | 9999px | 胶囊按钮、圆形头像 |

---

## 7. Cautions（注意事项）

### Never Do

- **不要使用亮色背景作为默认**：本产品是暗色优先，任何白色背景都会破坏沉浸感
- **不要在标题上使用纯白 (#FFFFFF)**：使用 `--color-text-primary` (#F0F0F3) 替代，略带冷调更和谐
- **不要让 Accent 色超过两种同时出现**：Cyan 和 Purple 是互补关系，不是叠加关系
- **不要在深色底上使用大面积低对比度文字**：次级文本至少保持 4.5:1 对比度
- **不要使用粗重的 box-shadow**：暗色主题下用 Glow（带色彩的阴影）替代灰色阴影
- **不要使用彩色渐变作为大面积背景**：渐变仅用于 CTA 按钮和小装饰元素
- **不要在非代码区域使用等宽字体**：JetBrains Mono 仅用于代码块、Terminal、行内代码
- **不要使用圆角 > 12px 的容器**：过大的圆角会破坏技术工具的"精确感"

### Prefer

- 使用 `backdrop-filter: blur()` 替代纯色背景实现毛玻璃效果
- 使用半透明边框 `rgba(255,255,255,0.08)` 替代实色边框
- 使用 Glow 替代 box-shadow 增加深度
- 使用 CSS 变量引用颜色，不硬编码 HEX 值
- 代码块使用等宽字体 + 语法高亮，而非截图或 SVG
- 文本层级靠 font-weight 和 font-size 区分，不靠颜色

---

## 8. Responsive Behavior（响应式行为）

### Breakpoints

| Name | Width | Behavior |
|------|-------|----------|
| Mobile | < 640px | 单列堆叠，Terminal 窗口全宽，字号缩小一档 |
| Tablet | 640–1024px | 2 列功能网格，Terminal 居中 |
| Desktop | 1024–1440px | 3 列功能网格，完整布局 |
| Wide | > 1440px | Container 居中，最大 1200px，两侧留白 |

### Adaptation Rules

- **Hero 区域**：移动端 Display → H1 字号，副标题隐藏或折叠
- **功能六宫格**：Desktop 3×2 → Tablet 2×3 → Mobile 1×6
- **Terminal 演示区**：始终全宽但有 max-width 960px 限制；移动端字号降至 Code-sm (13px)
- **导航栏**：Desktop 完整链接 → Mobile 汉堡菜单
- **按钮**：移动端 Primary 按钮全宽，Secondary 按钮全宽描边

---

## 9. Agent Prompt Guide（Agent 生成指南）

### Key Instructions

1. **暗色优先**：所有页面默认使用暗色主题，不生成亮色版本
2. **CSS 变量强制**：所有颜色必须通过 `var(--color-*)` 引用，不允许硬编码 HEX
3. **代码区必须等宽**：任何包含命令、代码、Terminal 输出的区域必须使用 `var(--font-mono)`
4. **Glow 代替 Shadow**：悬浮效果使用带色彩的光晕，不用灰色阴影
5. **渐变克制**：渐变仅用于 Primary 按钮、Hero 装饰线条，不用于大面积背景
6. **间距用 scale**：使用 `var(--space-*)` 而非任意 px 值
7. **Terminal 窗口**：必须有 macOS 三色圆点标题栏，这是品牌辨识度关键
8. **动效克制**：最多 2 个动画（Hero 入场 + Terminal 打字效果），不过度动画
9. **对比度检查**：所有文本与背景对比度 ≥ 4.5:1（WCAG AA）

---

## 10. CSS Design Tokens（设计令牌）

```css
:root {
  /* ========== BACKGROUND ========== */
  --color-bg-base: #0A0A0B;
  --color-bg-surface: #111113;
  --color-bg-elevated: #18181B;
  --color-bg-subtle: #1E1E22;
  --color-bg-hover: #27272A;
  --color-bg-active: #2E2E33;

  /* ========== TEXT / FOREGROUND ========== */
  --color-text-primary: #F0F0F3;
  --color-text-secondary: #A1A1AA;
  --color-text-tertiary: #71717A;
  --color-text-muted: #52525B;
  --color-text-inverse: #0A0A0B;

  /* ========== ACCENT — CYAN ========== */
  --color-accent-cyan: #00C9FF;
  --color-accent-cyan-hover: #33D4FF;
  --color-accent-cyan-muted: rgba(0, 201, 255, 0.15);

  /* ========== ACCENT — PURPLE ========== */
  --color-accent-purple: #7B61FF;
  --color-accent-purple-hover: #9580FF;
  --color-accent-purple-muted: rgba(123, 97, 255, 0.15);

  /* ========== CODE HIGHLIGHT ========== */
  --color-code-green: #00FF88;
  --color-code-green-muted: rgba(0, 255, 136, 0.12);
  --color-code-yellow: #FFD866;
  --color-code-red: #FF6B6B;
  --color-code-orange: #FF9F43;
  --color-code-comment: #6A9955;
  --color-code-keyword: #C586C0;
  --color-code-function: #DCDCAA;
  --color-code-string: #CE9178;
  --color-code-variable: #9CDCFE;

  /* ========== BORDER ========== */
  --color-border-default: rgba(255, 255, 255, 0.08);
  --color-border-subtle: rgba(255, 255, 255, 0.04);
  --color-border-strong: rgba(255, 255, 255, 0.15);
  --color-border-accent: rgba(0, 201, 255, 0.40);

  /* ========== SEMANTIC ========== */
  --color-success: #00FF88;
  --color-warning: #FFD866;
  --color-danger: #FF6B6B;
  --color-info: #00C9FF;

  /* ========== GRADIENT ========== */
  --gradient-accent: linear-gradient(135deg, #00C9FF 0%, #7B61FF 100%);
  --gradient-accent-hover: linear-gradient(135deg, #33D4FF 0%, #9580FF 100%);
  --gradient-hero-glow: radial-gradient(ellipse at 50% 0%, rgba(0, 201, 255, 0.12) 0%, transparent 60%);
  --gradient-terminal-glow: radial-gradient(ellipse at 50% 100%, rgba(0, 255, 136, 0.08) 0%, transparent 50%);

  /* ========== TYPOGRAPHY ========== */
  --font-heading: 'Inter', -apple-system, 'SF Pro Display', 'Segoe UI', Roboto, sans-serif;
  --font-body: 'Inter', -apple-system, 'SF Pro Text', 'Segoe UI', Roboto, sans-serif;
  --font-mono: 'JetBrains Mono', 'Fira Code', 'SF Mono', 'Cascadia Code', 'Menlo', monospace;

  --text-display: 3.5rem;
  --text-h1: 2.5rem;
  --text-h2: 1.75rem;
  --text-h3: 1.375rem;
  --text-h4: 1.125rem;
  --text-body: 1rem;
  --text-body-sm: 0.875rem;
  --text-caption: 0.8125rem;
  --text-overline: 0.6875rem;
  --text-code: 0.875rem;
  --text-code-sm: 0.8125rem;

  --leading-display: 1.05;
  --leading-h1: 1.15;
  --leading-h2: 1.25;
  --leading-h3: 1.35;
  --leading-h4: 1.40;
  --leading-body: 1.65;
  --leading-body-sm: 1.55;
  --leading-code: 1.70;

  --tracking-display: -0.03em;
  --tracking-h1: -0.02em;
  --tracking-h2: -0.01em;
  --tracking-overline: 0.08em;

  --weight-regular: 400;
  --weight-medium: 500;
  --weight-semibold: 600;
  --weight-bold: 700;
  --weight-extrabold: 800;

  /* ========== SPACING ========== */
  --space-1: 4px;
  --space-2: 8px;
  --space-3: 12px;
  --space-4: 16px;
  --space-5: 20px;
  --space-6: 24px;
  --space-8: 32px;
  --space-10: 40px;
  --space-12: 48px;
  --space-16: 64px;
  --space-20: 80px;
  --space-24: 96px;

  /* ========== BORDER RADIUS ========== */
  --radius-sm: 4px;
  --radius-md: 8px;
  --radius-lg: 12px;
  --radius-xl: 16px;
  --radius-2xl: 20px;
  --radius-full: 9999px;

  /* ========== SHADOW / GLOW ========== */
  --shadow-subtle: 0 1px 2px rgba(0, 0, 0, 0.3);
  --shadow-raised: 0 4px 12px rgba(0, 0, 0, 0.4);
  --shadow-floating: 0 8px 24px rgba(0, 0, 0, 0.5);
  --shadow-overlay: 0 16px 48px rgba(0, 0, 0, 0.6);
  --glow-cyan: 0 0 20px rgba(0, 201, 255, 0.15);
  --glow-purple: 0 0 20px rgba(123, 97, 255, 0.15);
  --glow-green: 0 0 20px rgba(0, 255, 136, 0.10);

  /* ========== Z-INDEX ========== */
  --z-base: 0;
  --z-sticky: 100;
  --z-dropdown: 200;
  --z-overlay: 300;
  --z-modal: 400;
  --z-toast: 500;

  /* ========== LAYOUT ========== */
  --container-max: 1200px;
  --container-narrow: 960px;
  --container-tight: 720px;
  --nav-height: 64px;
  --terminal-titlebar: 36px;

  /* ========== TRANSITION ========== */
  --transition-fast: 150ms cubic-bezier(0.4, 0, 0.2, 1);
  --transition-default: 250ms cubic-bezier(0.4, 0, 0.2, 1);
  --transition-slow: 400ms cubic-bezier(0.4, 0, 0.2, 1);
}
```
