#!/usr/bin/env bash
# magent 基本用法示例
# Usage: bash examples/basic-usage.sh

set -euo pipefail

echo "============================================"
echo "magent 基本用法示例"
echo "============================================"
echo ""

# 基础命令格式
echo "1. 基础命令格式"
echo '   magent "你的问题"'
echo ""

# 系统健康检查
echo "2. 系统健康检查"
echo '   magent "检查系统健康状况"'
echo ""

# App 管理
echo "3. App 管理"
echo '   magent "列出所有已安装的应用"'
echo '   magent "搜索 Xcode"'
echo '   magent "安装 Homebrew"'
echo ""

# 文件操作
echo "4. 文件操作"
echo '   magent "查找 Downloads 目录下大于 100MB 的文件"'
echo '   magent "搜索包含密码的文档"'
echo ""

# 进程管理
echo "5. 进程管理"
echo '   magent "查看 CPU 占用最高的进程"'
echo '   magent "结束占用内存过多的进程"'
echo ""

# 内存清理
echo "6. 内存清理"
echo '   magent "清理内存缓存"'
echo '   magent "分析内存使用情况"'
echo ""

# 磁盘分析
echo "7. 磁盘分析"
echo '   magent "分析磁盘使用情况"'
echo '   magent "查找占用空间最大的文件夹"'
echo ""

# Homebrew 管理
echo "8. Homebrew 管理"
echo '   magent "检查可更新的包"'
echo '   magent "更新所有包"'
echo '   magent "清理 brew 缓存"'
echo ""

# 故障诊断
echo "9. 故障诊断"
echo '   magent "诊断为什么电脑很卡"'
echo '   magent "检查网络连接问题"'
echo ""

# JSON 输出
echo "10. JSON 输出（用于脚本集成）"
echo '   magent "检查磁盘空间" --json'
echo '   magent "查看进程" --json --limit 10'
echo ""

# 子命令
echo "11. 子命令"
echo '   magent init           # 初始化配置'
echo '   magent doctor         # 运行诊断'
echo '   magent config --list  # 查看配置'
echo '   magent history        # 查看历史'
echo ""

echo "============================================"
echo "更多用法请参考: https://github.com/guoqinchen/macOSAgent"
echo "============================================"
