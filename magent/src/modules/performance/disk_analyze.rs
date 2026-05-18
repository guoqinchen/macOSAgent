//! Disk analyzer tool — analyze disk usage, find large files and cache directories

use crate::tools::{Tool, ToolOutput};
use anyhow::Result;
use serde_json::json;

/// Disk analyzer tool
pub struct DiskAnalyzeTool;

impl DiskAnalyzeTool {
    pub fn new() -> Self {
        Self
    }

    /// Get disk space overview
    fn disk_space(&self) -> Result<ToolOutput> {
        let output = crate::tools::ShellExecutor::execute("df", &["-h", "."])?;

        if !output.success() {
            return Ok(ToolOutput::error(format!("df failed: {}", output.stderr)));
        }

        let lines: Vec<&str> = output.stdout.lines().collect();
        let mut result = String::new();
        let mut metadata = Vec::new();

        for line in lines.iter().skip(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 6 {
                let filesystem = parts[0];
                let size = parts[1];
                let used = parts[2];
                let available = parts[3];
                let capacity = parts[4];
                let mounted = parts[5];

                // Skip system filesystems
                if filesystem.starts_with("/dev/") && mounted.starts_with("/") {
                    result.push_str(&format!(
                        "📦 {} (挂载点: {})\n   容量: {} | 已用: {} | 可用: {} | 占用: {}\n\n",
                        filesystem, mounted, size, used, available, capacity
                    ));
                    metadata.push(json!({
                        "filesystem": filesystem,
                        "mounted": mounted,
                        "size": size,
                        "used": used,
                        "available": available,
                        "capacity": capacity
                    }));
                }
            }
        }

        Ok(ToolOutput::success_with_metadata(
            result,
            json!({ "disks": metadata }),
        ))
    }

    /// Find large files in a directory
    fn find_large_files(&self, path: &str, min_size_mb: usize) -> Result<ToolOutput> {
        // Use find to locate files larger than min_size_mb MB
        let size_arg = format!("+{}M", min_size_mb);
        let output = crate::tools::ShellExecutor::execute(
            "find",
            &[
                path, "-type", "f", "-size", &size_arg, "-exec", "ls", "-lh", "{}", ";",
            ],
        )?;

        if !output.success() {
            return Ok(ToolOutput::error(format!("find failed: {}", output.stderr)));
        }

        let lines: Vec<&str> = output.stdout.lines().collect();
        if lines.is_empty() {
            return Ok(ToolOutput::success(&format!(
                "在 {} 中未找到大于 {}MB 的文件",
                path, min_size_mb
            )));
        }

        // Parse ls -lh output for file sizes and paths
        let mut files: Vec<(String, String)> = Vec::new();
        for line in &lines {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 9 {
                let size = parts[4];
                let file_path = parts[8..].join(" ");
                files.push((size.to_string(), file_path));
            }
        }

        // Sort by size
        files.sort_by(|a, b| {
            let parse_size = |s: &str| -> f64 {
                let num: f64 = s
                    .replace("G", "e9")
                    .replace("M", "e6")
                    .replace("K", "e3")
                    .parse()
                    .unwrap_or(0.0);
                num
            };
            parse_size(&b.0)
                .partial_cmp(&parse_size(&a.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let top_files: Vec<String> = files
            .iter()
            .take(20)
            .map(|(size, path)| format!("{}  {}", size, path))
            .collect();

        let result = format!(
            "在 {} 中找到 {} 个大于 {}MB 的文件:\n\n{}\n\n显示最大的 20 个文件",
            path,
            lines.len(),
            min_size_mb,
            top_files.join("\n")
        );

        Ok(ToolOutput::success_with_metadata(
            result,
            json!({ "count": lines.len(), "files": files.iter().take(20).collect::<Vec<_>>() }),
        ))
    }

    /// Analyze cache and temporary directories
    fn analyze_caches(&self) -> Result<ToolOutput> {
        let cache_dirs = vec![
            ("~/Library/Caches", "用户缓存"),
            ("~/Library/Logs", "用户日志"),
            ("/tmp", "系统临时文件"),
            ("/var/tmp", "系统临时文件"),
            ("~/Downloads", "下载目录"),
        ];

        let mut result = String::from("📁 缓存和临时目录分析:\n\n");
        let mut total_size: u64 = 0;
        let mut metadata = Vec::new();

        for (dir, desc) in cache_dirs {
            let expanded = shellexp::expand(dir).unwrap_or(dir.to_string());
            let output = crate::tools::ShellExecutor::execute("du", &["-sh", &expanded]);

            match output {
                Ok(out) if out.success() => {
                    let size = out.stdout.trim().split('\t').next().unwrap_or("未知");
                    let size_bytes = Self::parse_size_to_bytes(size);
                    total_size += size_bytes;
                    result.push_str(&format!(
                        "{} ({})\n  大小: {} | 路径: {}\n\n",
                        desc, dir, size, expanded
                    ));
                    metadata.push(json!({ "description": desc, "path": expanded, "size": size }));
                }
                _ => {
                    result.push_str(&format!(
                        "{} ({})\n  状态: 目录不存在或无法访问\n\n",
                        desc, dir
                    ));
                }
            }
        }

        result.push_str(&format!(
            "📊 总计约: {} (约 {:.1} GB)",
            Self::format_bytes(total_size),
            total_size as f64 / 1e9
        ));

        Ok(ToolOutput::success_with_metadata(
            result,
            json!({ "caches": metadata, "total_bytes": total_size }),
        ))
    }

    fn parse_size_to_bytes(size_str: &str) -> u64 {
        let size_str = size_str.trim();
        let num_str: String = size_str
            .chars()
            .filter(|c| c.is_numeric() || *c == '.')
            .collect();
        let num: f64 = num_str.parse().unwrap_or(0.0);

        if size_str.ends_with("G") || size_str.ends_with("GB") {
            (num * 1e9) as u64
        } else if size_str.ends_with("M") || size_str.ends_with("MB") {
            (num * 1e6) as u64
        } else if size_str.ends_with("K") || size_str.ends_with("KB") {
            (num * 1e3) as u64
        } else {
            num as u64
        }
    }

    fn format_bytes(bytes: u64) -> String {
        if bytes >= 1_000_000_000 {
            format!("{:.1} GB", bytes as f64 / 1_000_000_000.0)
        } else if bytes >= 1_000_000 {
            format!("{:.1} MB", bytes as f64 / 1_000_000.0)
        } else if bytes >= 1_000 {
            format!("{:.1} KB", bytes as f64 / 1_000.0)
        } else {
            format!("{} B", bytes)
        }
    }
}

impl Tool for DiskAnalyzeTool {
    fn name(&self) -> &str {
        "disk_analyze"
    }

    fn description(&self) -> &str {
        "磁盘分析：查看磁盘空间、查找大文件、分析缓存目录占用"
    }

    fn parameters_schema(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["space", "large_files", "caches"],
                    "description": "操作类型: space=磁盘空间, large_files=查找大文件, caches=缓存分析"
                },
                "path": {
                    "type": "string",
                    "description": "要搜索的目录路径 (用于 large_files)"
                },
                "min_size_mb": {
                    "type": "integer",
                    "description": "最小文件大小 MB (用于 large_files, 默认 100)",
                    "default": 100
                }
            },
            "required": ["action"]
        })
    }

    fn is_dangerous(&self) -> bool {
        false
    }

    fn execute(&self, args: &serde_json::Value) -> Result<ToolOutput> {
        let action = args
            .get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("space");

        match action {
            "space" => self.disk_space(),
            "large_files" => {
                let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("~/");
                let min_size = args
                    .get("min_size_mb")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(100) as usize;
                self.find_large_files(path, min_size)
            }
            "caches" => self.analyze_caches(),
            _ => Ok(ToolOutput::error(
                "无效操作，请使用 'space', 'large_files' 或 'caches'",
            )),
        }
    }
}

// Workaround for shellexp not being available
mod shellexp {
    pub fn expand(path: &str) -> Option<String> {
        if path == "~" {
            std::env::var("HOME").ok()
        } else if path.starts_with("~/") {
            std::env::var("HOME")
                .ok()
                .map(|h| format!("{}/{}", h, &path[2..]))
        } else {
            Some(path.to_string())
        }
    }
}
