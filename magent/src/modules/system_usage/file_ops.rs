//! File Operations tool — browse, search, copy, move, delete, trash files

use anyhow::Result;
use serde_json::Value;

use crate::tools::applescript::AppleScriptExecutor;
use crate::tools::{shell::ShellExecutor, Tool, ToolOutput};

/// Paths that are too dangerous to delete (absolute or root-relative)
const DANGEROUS_PATHS: &[&str] = &[
    "/", "/bin", "/sbin", "/usr", "/System", "/Library", "/private",
];

/// Check if a path is a dangerous system path that should not be deleted.
/// Returns Some(reason) if dangerous, None if safe.
fn check_dangerous_path(path: &str) -> Option<String> {
    // Normalize path: expand ~ and resolve .. traversal
    let abs = if path.starts_with('/') {
        path.to_string()
    } else if path.starts_with("~/") {
        std::env::var("HOME")
            .map(|h| format!("{}/{}", h, &path[2..]))
            .unwrap_or_else(|_| path.to_string())
    } else if path.starts_with('~') {
        std::env::var("HOME")
            .map(|h| format!("{}/{}", h, &path[1..]))
            .unwrap_or_else(|_| path.to_string())
    } else {
        std::env::current_dir()
            .map(|d| format!("{}/{}", d.display(), path))
            .unwrap_or_else(|_| path.to_string())
    };

    // Resolve . and .. to detect path traversal escape attempts
    let resolved = std::path::Path::new(&abs)
        .components()
        .filter(|c| !matches!(c, std::path::Component::CurDir))
        .fold(std::path::PathBuf::new(), |mut acc, c| {
            match c {
                std::path::Component::ParentDir => {
                    acc.pop();
                }
                _ => acc.push(c.as_os_str()),
            }
            acc
        })
        .display()
        .to_string();

    for dangerous in DANGEROUS_PATHS {
        if resolved == *dangerous || resolved.starts_with(&format!("{}/", dangerous)) {
            return Some(format!(
                "拒绝删除系统关键路径 '{}'（属于 {})",
                path, dangerous
            ));
        }
    }

    // Warn about paths that look like root-level targets
    if path == "/" || path == "~" || path == "/*" {
        return Some(format!("拒绝删除根路径 '{}'", path));
    }

    None
}

/// File Operations tool for macOS file management
pub struct FileOpsTool;

impl FileOpsTool {
    /// Create a new FileOpsTool
    pub fn new() -> Self {
        Self
    }

    /// Browse a directory and list its contents
    fn browse(&self, path: &str) -> Result<ToolOutput> {
        let output = ShellExecutor::execute("ls", &["-la", path])?;

        if !output.success() {
            return Ok(ToolOutput::error(format!(
                "无法浏览目录 '{}': {}",
                path, output.stderr
            )));
        }

        let entries: Vec<Value> = output
            .stdout
            .lines()
            .skip(1) // Skip "total X" line
            .filter(|l| !l.is_empty())
            .map(|line| {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 9 {
                    let permissions = parts[0];
                    let name = parts[8..].join(" ");
                    let is_dir = permissions.starts_with('d');
                    let size = parts[4];
                    let date = format!("{} {} {}", parts[5], parts[6], parts[7]);
                    serde_json::json!({
                        "name": name,
                        "type": if is_dir { "directory" } else { "file" },
                        "size": size,
                        "date": date,
                        "permissions": permissions,
                    })
                } else {
                    serde_json::json!({"raw": line})
                }
            })
            .collect();

        Ok(ToolOutput::success_with_metadata(
            format!("目录 '{}' 包含 {} 个条目", path, entries.len()),
            serde_json::json!({"path": path, "entries": entries}),
        ))
    }

    /// Search for files by pattern in a directory (shell-safe, no injection)
    fn search(&self, pattern: &str, dir: &str) -> Result<ToolOutput> {
        // Use parameterized args to prevent shell injection — pattern/dir are NOT interpreted by shell
        let output = ShellExecutor::execute("find", &[dir, "-name", pattern, "-maxdepth", "5"])?;

        if output.stdout.is_empty() {
            return Ok(ToolOutput::success(format!(
                "在 '{}' 中未找到匹配 '{}' 的文件",
                dir, pattern
            )));
        }

        let results: Vec<Value> = output
            .stdout
            .lines()
            .filter(|l| !l.is_empty())
            .map(|path| serde_json::json!({"path": path}))
            .collect();

        Ok(ToolOutput::success_with_metadata(
            format!(
                "在 '{}' 中找到 {} 个匹配 '{}' 的文件",
                dir,
                results.len(),
                pattern
            ),
            serde_json::json!({"pattern": pattern, "directory": dir, "results": results}),
        ))
    }

    /// Copy a file
    fn copy_file(&self, src: &str, dst: &str) -> Result<ToolOutput> {
        let output = ShellExecutor::execute("cp", &["-R", src, dst])?;

        if output.success() {
            Ok(ToolOutput::success(format!("✅ 已复制: {} → {}", src, dst)))
        } else {
            Ok(ToolOutput::error(format!(
                "复制失败: {} → {}: {}",
                src, dst, output.stderr
            )))
        }
    }

    /// Move a file
    fn move_file(&self, src: &str, dst: &str) -> Result<ToolOutput> {
        let output = ShellExecutor::execute("mv", &[src, dst])?;

        if output.success() {
            Ok(ToolOutput::success(format!("✅ 已移动: {} → {}", src, dst)))
        } else {
            Ok(ToolOutput::error(format!(
                "移动失败: {} → {}: {}",
                src, dst, output.stderr
            )))
        }
    }

    /// Delete a file permanently (with dangerous-path protection)
    fn delete_file(&self, path: &str) -> Result<ToolOutput> {
        // Guard against deleting system-critical paths
        if let Some(reason) = check_dangerous_path(path) {
            return Ok(ToolOutput::error(reason));
        }
        let output = ShellExecutor::execute("/bin/rm", &["-rf", path])?;

        if output.success() {
            Ok(ToolOutput::success(format!("✅ 已永久删除: {}", path)))
        } else {
            Ok(ToolOutput::error(format!(
                "删除失败: {}: {}",
                path, output.stderr
            )))
        }
    }

    /// Move a file to Trash using AppleScript (with shell-safe path escaping)
    fn trash_file(&self, path: &str) -> Result<ToolOutput> {
        // Expand ~ to home directory
        let expanded_path = if path.starts_with("~/") {
            std::env::var("HOME")
                .map(|h| format!("{}/{}", h, &path[2..]))
                .unwrap_or_else(|_| path.to_string())
        } else {
            path.to_string()
        };

        // Escape path for AppleScript: backslash → double backslash, quotes → escaped quotes, null → removed
        let escaped_path = expanded_path
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\0', "");

        let script = format!(
            "tell application \"Finder\"\n  delete (POSIX file \"{}\")\nend tell",
            escaped_path
        );
        let output = AppleScriptExecutor::execute(&script)?;

        if output.success() {
            Ok(ToolOutput::success(format!("✅ 已移至废纸篓: {}", path)))
        } else {
            // Fallback: use mv to ~/.Trash
            let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
            let filename = path.rsplit('/').next().unwrap_or("file");
            let trash_path = format!("{}/.Trash/{}", home, filename);
            let mv_output = ShellExecutor::execute("mv", &[path, &trash_path])?;

            if mv_output.success() {
                Ok(ToolOutput::success(format!("✅ 已移至废纸篓: {}", path)))
            } else {
                Ok(ToolOutput::error(format!(
                    "移至废纸篓失败: {}: {}",
                    path, mv_output.stderr
                )))
            }
        }
    }
}

impl Tool for FileOpsTool {
    fn name(&self) -> &str {
        "file_ops"
    }

    fn description(&self) -> &str {
        "文件操作：浏览目录、搜索文件、复制/移动/删除/移至废纸篓"
    }

    fn parameters_schema(&self) -> Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["browse", "search", "copy", "move", "delete", "trash"],
                    "description": "操作类型：browse=浏览目录, search=搜索文件, copy=复制, move=移动, delete=永久删除, trash=移至废纸篓"
                },
                "path": {
                    "type": "string",
                    "description": "目标文件/目录路径"
                },
                "destination": {
                    "type": "string",
                    "description": "目标路径（copy/move 操作使用）"
                },
                "pattern": {
                    "type": "string",
                    "description": "搜索模式（search 操作使用，支持通配符）"
                },
                "directory": {
                    "type": "string",
                    "description": "搜索目录（search 操作使用，默认为当前目录）",
                    "default": "."
                }
            },
            "required": ["action", "path"]
        })
    }

    fn is_dangerous(&self) -> bool {
        // Delete and move can be destructive
        true
    }

    fn execute(&self, args: &Value) -> Result<ToolOutput> {
        let action = args
            .get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("browse");

        match action {
            "browse" => {
                let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
                self.browse(path)
            }
            "search" => {
                let pattern = args.get("pattern").and_then(|v| v.as_str()).unwrap_or("*");
                let dir = args
                    .get("directory")
                    .and_then(|v| v.as_str())
                    .unwrap_or(".");
                self.search(pattern, dir)
            }
            "copy" => {
                let src = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
                let dst = args
                    .get("destination")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if src.is_empty() || dst.is_empty() {
                    return Ok(ToolOutput::error("copy 操作需要 path 和 destination 参数"));
                }
                self.copy_file(src, dst)
            }
            "move" => {
                let src = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
                let dst = args
                    .get("destination")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if src.is_empty() || dst.is_empty() {
                    return Ok(ToolOutput::error("move 操作需要 path 和 destination 参数"));
                }
                self.move_file(src, dst)
            }
            "delete" => {
                let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
                if path.is_empty() {
                    return Ok(ToolOutput::error("delete 操作需要 path 参数"));
                }
                self.delete_file(path)
            }
            "trash" => {
                let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
                if path.is_empty() {
                    return Ok(ToolOutput::error("trash 操作需要 path 参数"));
                }
                self.trash_file(path)
            }
            _ => Ok(ToolOutput::error(format!(
                "未知操作: {}，支持: browse, search, copy, move, delete, trash",
                action
            ))),
        }
    }
}
