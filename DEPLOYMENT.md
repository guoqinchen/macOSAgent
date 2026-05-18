# 部署指南

> 本文档详细介绍了如何在 macOS 上部署和运行 magent 项目。

---

## 目录

- [系统要求](#系统要求)
- [安装方式](#安装方式)
- [配置指南](#配置指南)
- [验证安装](#验证安装)
- [常见问题](#常见问题)
- [卸载指南](#卸载指南)

---

## 系统要求

### 硬件要求

| 组件 | 最低要求 | 推荐配置 |
|------|----------|----------|
| 操作系统 | macOS 12.0+ | macOS 14.0+ |
| 处理器 | Apple M1 或 Intel i5 | Apple M2+ / Intel i7+ |
| 内存 | 4 GB RAM | 8 GB+ RAM |
| 存储 | 500 MB 可用空间 | 1 GB+ 可用空间 |
| 网络 | 稳定的互联网连接（用于 LLM API 调用） | 稳定的互联网连接 |

### 软件依赖

| 依赖 | 版本要求 | 用途 |
|------|----------|------|
| Rust | 1.75+ | 编译运行时（仅从源码编译时需要） |
| Cargo | 与 Rust 配套 | 包管理（仅从源码编译时需要） |
| Homebrew | 最新版 | 可选，用于一键安装 |

### 环境变量

| 变量名 | 用途 | 必填 |
|--------|------|------|
| `OPENAI_API_KEY` | OpenAI API Key | 是（如果使用 OpenAI） |
| `ANTHROPIC_API_KEY` | Anthropic API Key | 是（如果使用 Claude） |

---

## 安装方式

### 方式一：Homebrew（推荐）

#### 1. 添加 Tap

```bash
brew tap guoqinchen/magent
```

#### 2. 安装 magent

```bash
brew install magent
```

#### 3. 初始化配置

```bash
magent init
```

#### 4. 更新 magent

```bash
brew upgrade magent
```

---

### 方式二：从源码编译

#### 1. 克隆仓库

```bash
git clone https://github.com/guoqinchen/macOSAgent.git
cd macOSAgent
```

#### 2. 环境准备

确保已安装 Rust 工具链：

```bash
# 检查 Rust 版本
rustc --version

# 如果未安装，通过 rustup 安装
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"
```

#### 3. 编译项目

```bash
cd magent

# 开发模式编译
cargo build

# 生产模式编译（推荐）
cargo build --release
```

编译后的二进制文件位于 `target/release/magent`。

#### 4. 安装到系统路径

```bash
# macOS 系统路径
sudo cp target/release/magent /usr/local/bin/

# 或者使用提供的安装脚本
cd ..
bash scripts/install.sh
```

---

### 方式三：二进制文件安装（预编译版本）

#### 1. 下载预编译二进制

访问 [GitHub Releases](https://github.com/guoqinchen/macOSAgent/releases) 下载最新版本的 `magent-macos-x86_64` 或 `magent-macos-arm64`。

#### 2. 授予执行权限

```bash
chmod +x magent-macos-arm64
sudo mv magent-macos-arm64 /usr/local/bin/magent
```

---

## 配置指南

### 1. 快速配置（推荐）

运行初始化向导：

```bash
magent init
```

这将引导你：
1. 选择 LLM 提供商（OpenAI / Claude）
2. 输入 API Key
3. 选择默认模型

### 2. 手动配置

#### 创建配置目录

```bash
mkdir -p ~/.magent
```

#### 配置文件位置

配置文件位于：`~/.magent/config.toml`

#### 配置文件格式

```toml
# LLM 配置
llm_provider = "claude"  # 可选: "openai", "claude"

# OpenAI 配置（仅当使用 OpenAI 时需要）
openai_api_key = "sk-your-openai-api-key"
openai_model = "gpt-4o"

# Claude 配置（仅当使用 Claude 时需要）
anthropic_api_key = "sk-ant-your-anthropic-api-key"
anthropic_model = "claude-sonnet-4-20250514"

# 默认输出格式
default_format = "friendly"  # 可选: "friendly", "json"
```

#### 使用环境变量（更安全）

不推荐将 API Key 写入配置文件，建议使用环境变量：

```bash
# OpenAI
export OPENAI_API_KEY="sk-your-openai-api-key"

# Claude
export ANTHROPIC_API_KEY="sk-ant-your-anthropic-api-key"
```

可将环境变量添加到 `~/.zshrc` 或 `~/.bash_profile` 以永久生效：

```bash
echo 'export OPENAI_API_KEY="sk-your-openai-api-key"' >> ~/.zshrc
source ~/.zshrc
```

### 3. 查看当前配置

```bash
# 简洁输出
magent config

# 完整配置（JSON 格式）
magent config --list
```

---

## 验证安装

### 1. 检查版本

```bash
magent --version
```

期望输出：
```
magent 0.1.0
```

### 2. 运行环境诊断

```bash
magent doctor
```

这将检查：
- macOS 版本
- Homebrew 安装
- Rust 工具链（如果从源码编译）
- 网络连接
- 配置文件完整性

### 3. 首次运行测试

```bash
# 简单查询（如果已配置）
magent "检查系统健康状况"
```

### 4. 运行测试套件（开发环境）

```bash
cd magent
cargo test
```

期望所有 129 个测试通过。

---

## 常见问题

### Q1: 权限被拒绝错误

**症状：**
```
Permission denied (os error 1)
```

**解决方法：**
```bash
# 检查配置目录权限
ls -la ~/.magent

# 如果权限不正确，修复权限
chmod 755 ~/.magent
chmod 644 ~/.magent/config.toml
```

### Q2: API Key 无效

**症状：**
```
❌ API Key 无效或已过期。请运行 'magent init' 重新配置 API Key。
```

**解决方法：**
1. 验证 API Key 是否正确
2. 检查 API Key 权限是否足够
3. 运行 `magent init` 重新配置

### Q3: 网络连接超时

**症状：**
```
⚠️ 网络连接失败。请检查网络状态，或尝试使用代理。
```

**解决方法：**

配置代理（如果需要）：
```bash
# 配置 HTTP 代理
export HTTP_PROXY=http://proxy.example.com:8080
export HTTPS_PROXY=http://proxy.example.com:8080

# 或使用 SOCKS5
export ALL_PROXY=socks5://proxy.example.com:1080
```

### Q4: Homebrew Tap 找不到

**症状：**
```
Error: No available formula with the name "magent"
```

**解决方法：**
```bash
# 确保已添加 tap
brew tap guoqinchen/magent

# 更新 Homebrew
brew update

# 再次安装
brew install magent
```

### Q5: 编译失败 - 链接错误

**症状：**
```
ld: library not found for...
```

**解决方法：**
```bash
# 更新 Xcode 命令行工具
xcode-select --install

# 或重新安装 rustup
rustup update
```

### Q6: 历史文件无法写入

**症状：**
```
Failed to open history file: Permission denied
```

**解决方法：**
```bash
# 检查并修复权限
mkdir -p ~/.magent
chmod 755 ~/.magent
touch ~/.magent/history.jsonl
chmod 644 ~/.magent/history.jsonl
```

---

## 卸载指南

### 完整卸载步骤

```bash
# 1. 停止所有正在运行的 magent 进程
pkill -f magent || true

# 2. 卸载二进制文件
brew uninstall magent       # 如果用 Homebrew 安装
# 或
sudo rm /usr/local/bin/magent  # 如果从源码安装

# 3. 删除配置文件
rm -rf ~/.magent

# 4. 移除 Homebrew Tap（可选）
brew untap guoqinchen/magent
```

### 保留数据的卸载

如果想保留配置和历史记录，只卸载程序：

```bash
# 只卸载二进制文件
brew uninstall magent
# 或
sudo rm /usr/local/bin/magent
```

---

## 生产环境部署建议

### 1. 配置管理

- 使用环境变量而非配置文件存储 API Key
- 考虑使用密钥管理系统（如 1Password CLI、Bitwarden CLI）
- 定期轮换 API Key

### 2. 日志和审计

历史记录自动保存在 `~/.magent/history.jsonl`，建议：
- 定期备份配置和历史
- 监控使用模式
- 清理旧的历史记录

### 3. 更新策略

- 订阅 GitHub Releases 通知
- 设置自动更新提醒
- 测试新版本后再在生产环境部署

### 4. 安全最佳实践

- 不要使用 `--yes` 标志自动确认危险操作
- 定期审查历史记录中的操作
- 使用最小权限原则运行

---

## 下一步

部署完成后，请参考：

- [README.md](../README.md) - 项目概览和快速开始
- [docs/getting-started.md](../docs/getting-started.md) - 使用指南
- [examples/](../examples/) - 使用示例
- [PRD.md](../PRD.md) - 产品功能介绍

---

## 获取帮助

- GitHub Issues: https://github.com/guoqinchen/macOSAgent/issues
- 在线文档: https://github.com/guoqinchen/macOSAgent/wiki

---

**文档版本**: 1.0  
**最后更新**: 2026-05-19  
**适用版本**: magent 0.1.0+
