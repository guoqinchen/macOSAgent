//! Doctor command — environment diagnostics and dependency checks

use anyhow::Result;

use crate::tools::shell::ShellExecutor;

/// Run the magent doctor: check environment, dependencies, and configuration
pub fn run_doctor() -> Result<()> {
    println!("🏥 magent Doctor — 环境诊断\n");
    println!("{}", "─".repeat(50));

    let mut all_pass = true;

    // 1. Check Rust version
    print!("📦 Rust 版本: ");
    let rust_output = ShellExecutor::execute("rustc", &["--version"]);
    match rust_output {
        Ok(o) if o.success() => {
            println!("✅ {}", o.stdout.trim());
        }
        _ => {
            println!("❌ 未安装");
            all_pass = false;
        }
    }

    // 2. Check macOS version
    print!("🖥  macOS 版本: ");
    let version_output = ShellExecutor::execute("sw_vers", &["-productVersion"]);
    match version_output {
        Ok(o) if o.success() => {
            let ver = o.stdout.trim();
            let parts: Vec<&str> = ver.split('.').collect();
            let major = parts
                .first()
                .and_then(|s| s.parse::<u32>().ok())
                .unwrap_or(0);
            if major >= 13 {
                println!("✅ macOS {}", ver);
            } else {
                println!("⚠️  macOS {} (建议 macOS 13+)", ver);
            }
        }
        _ => {
            println!("❌ 无法检测");
            all_pass = false;
        }
    }

    // 3. Check architecture
    print!("🔧 架构: ");
    let arch_output = ShellExecutor::execute("uname", &["-m"]);
    match arch_output {
        Ok(o) if o.success() => {
            let arch = o.stdout.trim();
            let label = if arch == "arm64" {
                "Apple Silicon"
            } else {
                "Intel"
            };
            println!("✅ {} ({})", label, arch);
        }
        _ => {
            println!("❌ 无法检测");
        }
    }

    // 4. Check API Key configuration
    print!("🔑 API Key: ");
    let has_openai = std::env::var("OPENAI_API_KEY").is_ok();
    let has_anthropic = std::env::var("ANTHROPIC_API_KEY").is_ok();

    // Also check config file
    let config = crate::config::AppConfig::load();
    let has_openai_config = config
        .as_ref()
        .ok()
        .and_then(|c| c.openai_api_key.as_ref())
        .is_some();
    let has_anthropic_config = config
        .as_ref()
        .ok()
        .and_then(|c| c.anthropic_api_key.as_ref())
        .is_some();

    if has_openai || has_openai_config {
        println!("✅ OpenAI Key 已配置");
    } else {
        println!("⚠️  OpenAI Key 未配置");
    }
    if has_anthropic || has_anthropic_config {
        println!("   ✅ Anthropic Key 已配置");
    } else {
        println!("   ⚠️  Anthropic Key 未配置");
    }

    if !has_openai && !has_anthropic && !has_openai_config && !has_anthropic_config {
        println!("   💡 运行 'magent init' 配置 API Key");
        all_pass = false;
    }

    // 5. Check config file
    print!("📁 配置文件: ");
    let config_path = crate::config::AppConfig::config_path();
    if config_path.exists() {
        println!("✅ {}", config_path.display());
    } else {
        println!("⚠️  未找到 (将使用默认配置)");
        println!("   💡 运行 'magent init' 创建配置文件");
    }

    // 6. Check Homebrew
    print!("🍺 Homebrew: ");
    let brew_output = ShellExecutor::execute("which", &["brew"]);
    match brew_output {
        Ok(o) if o.success() => {
            println!("✅ 已安装 ({})", o.stdout.trim());
        }
        _ => {
            println!("⚠️  未安装 (部分应用管理功能不可用)");
        }
    }

    // 7. Check osascript
    print!("📜 AppleScript (osascript): ");
    let osa_output = ShellExecutor::execute("which", &["osascript"]);
    match osa_output {
        Ok(o) if o.success() => {
            println!("✅ 可用");
        }
        _ => {
            println!("❌ 不可用");
            all_pass = false;
        }
    }

    // 8. Check permissions
    println!("\n🔐 权限检查:");
    let script = "tell application \"System Events\" to get name of every process";
    let perm_output = crate::tools::applescript::AppleScriptExecutor::execute(script);
    match perm_output {
        Ok(o) if o.success() => {
            println!("   ✅ 辅助功能: 已授权");
        }
        _ => {
            println!("   ❌ 辅助功能: 未授权");
            println!("   💡 在 系统偏好设置 > 隐私与安全性 > 辅助功能 中授权终端/magent");
        }
    }

    // Summary
    println!("{}", "─".repeat(50));
    if all_pass {
        println!("✅ magent 环境检查通过！");
    } else {
        println!("⚠️  部分检查未通过，请根据上述提示修复");
    }

    Ok(())
}
