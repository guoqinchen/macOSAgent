# Security Module (E 模块)

## Overview

安全防护模块提供 macOS 隐私审计、防火墙状态检查、安全事件查看等功能。

## Tools

| Tool              | Description                     | Actions                                             |
| ----------------- | ------------------------------- | --------------------------------------------------- |
| `privacy_audit`   | 隐私审计 - 检查应用隐私权限     | `list_services`, `check_service`, `list_apps`       |
| `firewall`        | 防火墙状态 - 检查 macOS 防火墙  | `status`, `list_blocked`                            |
| `security_events` | 安全事件 - 查看登录/sudo 等事件 | `logins`, `sudo_events`, `failed_logins`, `summary` |
| `file_vault`      | 文件保险箱 - 文件加密/解密      | `encrypt`, `decrypt`, `list_methods`                |

## Implementation Details

- **privacy_audit**: 使用 TCC 数据库和 system_profiler 查询隐私权限
- **firewall**: 使用 socketfilterfw 和 defaults 查询防火墙状态
- **security_events**: 使用 last/lastb/log show 查看安全事件

## macOS Security Best Practices

1. **最小权限原则** - 只授予应用必要的权限
2. **防火墙开启** - 始终保持防火墙开启
3. **定期审查** - 定期检查登录历史和 sudo 使用情况
4. **SIP 保护** - 保持系统完整性保护开启
5. **Gatekeeper** - 保持应用签名验证开启
