//! File Vault tool — encrypt/decrypt files and folders on macOS

use anyhow::Result;
use serde_json::Value;
use std::path::Path;

use crate::tools::{shell::ShellExecutor, Tool, ToolOutput};

/// File Vault tool for macOS — encrypt and decrypt files/folders
pub struct FileVaultTool;

impl FileVaultTool {
    pub fn new() -> Self {
        Self
    }

    /// Encrypt a file or folder using zip with password
    fn encrypt(&self, path: &str, password: &str) -> Result<ToolOutput> {
        let target_path = Path::new(path);
        if !target_path.exists() {
            return Ok(ToolOutput::error(format!("路径不存在: {}", path)));
        }

        let output_path = format!("{}.encrypted.zip", path);
        let is_dir = target_path.is_dir();

        let (cmd, args) = if is_dir {
            (
                "zip",
                vec![
                    "-r".to_string(),
                    "-e".to_string(),
                    "-P".to_string(),
                    password.to_string(),
                    output_path.clone(),
                    path.to_string(),
                ],
            )
        } else {
            (
                "zip",
                vec![
                    "-e".to_string(),
                    "-P".to_string(),
                    password.to_string(),
                    output_path.clone(),
                    path.to_string(),
                ],
            )
        };

        let output =
            ShellExecutor::execute(cmd, &args.iter().map(|s| s.as_str()).collect::<Vec<_>>())?;

        if !output.success() {
            return Ok(ToolOutput::error(format!(
                "加密失败: {}",
                output.stderr.trim()
            )));
        }

        Ok(ToolOutput::success_with_metadata(
            format!(
                "✅ 加密成功！\n\n原文件: {}\n加密文件: {}\n",
                path, output_path
            ),
            serde_json::json!({
                "action": "encrypt",
                "original_path": path,
                "encrypted_path": output_path,
                "is_directory": is_dir
            }),
        ))
    }

    /// Decrypt an encrypted zip file
    fn decrypt(
        &self,
        encrypted_path: &str,
        password: &str,
        output_dir: Option<&str>,
    ) -> Result<ToolOutput> {
        let target_path = Path::new(encrypted_path);
        if !target_path.exists() {
            return Ok(ToolOutput::error(format!("文件不存在: {}", encrypted_path)));
        }

        let target_dir = output_dir.unwrap_or(".");
        let output = ShellExecutor::execute_shell(&format!(
            "cd {} && unzip -P {} -o {} 2>&1",
            shell_quote(target_dir),
            shell_quote(password),
            shell_quote(encrypted_path)
        ))?;

        if !output.success() {
            return Ok(ToolOutput::error(format!(
                "解密失败，请检查密码是否正确: {}",
                output.stderr.trim()
            )));
        }

        Ok(ToolOutput::success_with_metadata(
            format!(
                "✅ 解密成功！\n\n加密文件: {}\n输出目录: {}\n",
                encrypted_path, target_dir
            ),
            serde_json::json!({
                "action": "decrypt",
                "encrypted_path": encrypted_path,
                "output_dir": target_dir
            }),
        ))
    }

    /// List available encryption methods
    fn list_methods(&self) -> Result<ToolOutput> {
        let methods = vec![
            ("zip", "zip -e", "使用 zip 加密（需要密码）"),
            ("gpg", "gpg -c", "使用 GPG AES-256 加密（需要安装 gpg）"),
        ];

        let result = format!(
            "🔐 macOS 文件加密方法:\n\n{}\n\n💡 推荐使用 zip 方式，无需额外安装软件",
            methods
                .iter()
                .map(|(name, cmd, desc)| format!("• {} — {} ({})", name, desc, cmd))
                .collect::<Vec<_>>()
                .join("\n")
        );

        Ok(ToolOutput::success_with_metadata(
            result,
            serde_json::json!({
                "methods": methods.iter().map(|(n, c, d)| {
                    serde_json::json!({"name": n, "command": c, "description": d})
                }).collect::<Vec<_>>()
            }),
        ))
    }
}

/// Escape shell arguments for safety
fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

impl Tool for FileVaultTool {
    fn name(&self) -> &str {
        "file_vault"
    }

    fn description(&self) -> &str {
        "文件保险箱：对指定文件/文件夹进行加密压缩或解密"
    }

    fn parameters_schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["encrypt", "decrypt", "list_methods"],
                    "description": "操作：encrypt=加密文件, decrypt=解密文件, list_methods=列出可用加密方法"
                },
                "path": {
                    "type": "string",
                    "description": "要加密的文件或文件夹路径"
                },
                "password": {
                    "type": "string",
                    "description": "加密/解密密码"
                },
                "output_dir": {
                    "type": "string",
                    "description": "解密输出目录（可选，默认当前目录）"
                }
            },
            "required": ["action"]
        })
    }

    fn is_dangerous(&self) -> bool {
        true
    }

    fn execute(&self, args: &Value) -> Result<ToolOutput> {
        let action = args
            .get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("list_methods");

        match action {
            "encrypt" => {
                let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
                let password = args.get("password").and_then(|v| v.as_str()).unwrap_or("");

                if path.is_empty() {
                    return Ok(ToolOutput::error("需要提供 path 参数"));
                }
                if password.is_empty() {
                    return Ok(ToolOutput::error("需要提供 password 参数"));
                }
                if password.len() < 4 {
                    return Ok(ToolOutput::error("密码长度至少 4 个字符"));
                }

                self.encrypt(path, password)
            }
            "decrypt" => {
                let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
                let password = args.get("password").and_then(|v| v.as_str()).unwrap_or("");
                let output_dir = args.get("output_dir").and_then(|v| v.as_str());

                if path.is_empty() {
                    return Ok(ToolOutput::error("需要提供 path 参数"));
                }
                if password.is_empty() {
                    return Ok(ToolOutput::error("需要提供 password 参数"));
                }

                self.decrypt(path, password, output_dir)
            }
            "list_methods" => self.list_methods(),
            _ => Ok(ToolOutput::error(format!(
                "未知操作: {}，支持: encrypt, decrypt, list_methods",
                action
            ))),
        }
    }
}
