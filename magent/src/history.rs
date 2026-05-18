//! Audit history log — JSONL append-only log for tool invocations

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

/// History log entry
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HistoryEntry {
    /// ISO 8601 timestamp
    pub timestamp: String,
    /// The original user query
    pub query: String,
    /// Name of the tool invoked
    pub tool_name: String,
    /// Arguments passed to the tool
    pub tool_args: serde_json::Value,
    /// Result of the tool execution
    pub result: String,
    /// Whether the user confirmed the operation
    pub confirmed: bool,
}

/// History log manager — JSONL append-only file
pub struct HistoryLog {
    path: PathBuf,
}

impl HistoryLog {
    /// Create a new HistoryLog pointing to ~/.magent/history.jsonl
    pub fn new() -> Result<Self> {
        let path = Self::history_path()?;
        Self::create_with_path(path)
    }

    /// Create a new HistoryLog with a custom path (for testing)
    pub fn new_with_path(path: PathBuf) -> Result<Self> {
        Self::create_with_path(path)
    }

    fn create_with_path(path: PathBuf) -> Result<Self> {
        if let Some(parent) = path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)?;
            }
        }
        Ok(Self { path })
    }

    /// Get the history file path
    fn history_path() -> Result<PathBuf> {
        let base = directories::ProjectDirs::from("com", "magent", "magent")
            .map(|d| d.config_dir().to_path_buf())
            .unwrap_or_else(|| {
                let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
                PathBuf::from(home).join(".magent")
            });
        Ok(base.join("history.jsonl"))
    }

    /// Append a new entry to the history log
    pub fn append(&self, entry: HistoryEntry) -> Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .with_context(|| format!("Failed to open history file: {}", self.path.display()))?;

        let mut line =
            serde_json::to_string(&entry).with_context(|| "Failed to serialize history entry")?;
        line.push('\n');

        file.write_all(line.as_bytes())
            .with_context(|| "Failed to write history entry")?;

        Ok(())
    }

    /// Query history entries by keyword filter
    pub fn query(&self, filter: &str) -> Result<Vec<HistoryEntry>> {
        let file = File::open(&self.path)
            .with_context(|| format!("Failed to open history file: {}", self.path.display()))?;

        let reader = BufReader::new(file);
        let filter_lower = filter.to_lowercase();
        let mut entries = Vec::new();

        for line in reader.lines() {
            let line = line?;
            if let Ok(entry) = serde_json::from_str::<HistoryEntry>(&line) {
                if entry.query.to_lowercase().contains(&filter_lower)
                    || entry.tool_name.to_lowercase().contains(&filter_lower)
                    || entry.result.to_lowercase().contains(&filter_lower)
                {
                    entries.push(entry);
                }
            }
        }

        // Return in reverse chronological order
        entries.reverse();
        Ok(entries)
    }

    /// Get the most recent N entries
    pub fn recent(&self, n: usize) -> Result<Vec<HistoryEntry>> {
        let file = File::open(&self.path)
            .with_context(|| format!("Failed to open history file: {}", self.path.display()))?;

        let reader = BufReader::new(file);
        let mut entries: Vec<HistoryEntry> = Vec::new();

        for line in reader.lines() {
            let line = line?;
            if let Ok(entry) = serde_json::from_str::<HistoryEntry>(&line) {
                entries.push(entry);
            }
        }

        // Return the last N entries in reverse chronological order
        let start = if entries.len() > n {
            entries.len() - n
        } else {
            0
        };
        let result: Vec<HistoryEntry> = entries.into_iter().skip(start).rev().collect();
        Ok(result)
    }

    /// Get total entry count
    pub fn count(&self) -> Result<usize> {
        if !self.path.exists() {
            return Ok(0);
        }
        let file = File::open(&self.path)?;
        let reader = BufReader::new(file);
        Ok(reader.lines().map_while(Result::ok).count())
    }

    /// Query entries by tool name
    pub fn query_by_tool(&self, tool_name: &str) -> Result<Vec<HistoryEntry>> {
        let file = File::open(&self.path)
            .with_context(|| format!("Failed to open history file: {}", self.path.display()))?;

        let reader = BufReader::new(file);
        let tool_lower = tool_name.to_lowercase();
        let mut entries = Vec::new();

        for line in reader.lines() {
            let line = line?;
            if let Ok(entry) = serde_json::from_str::<HistoryEntry>(&line) {
                if entry.tool_name.to_lowercase().contains(&tool_lower) {
                    entries.push(entry);
                }
            }
        }

        entries.reverse();
        Ok(entries)
    }

    /// Export history as JSON array
    pub fn export_json(&self, entries: &[HistoryEntry]) -> Result<String> {
        serde_json::to_string_pretty(entries).with_context(|| "Failed to serialize history entries")
    }

    /// Clear history (delete file)
    pub fn clear(&self) -> Result<()> {
        if self.path.exists() {
            fs::remove_file(&self.path)?;
        }
        Ok(())
    }

    /// Get statistics
    pub fn stats(&self) -> Result<HistoryStats> {
        let entries = self.all_entries()?;
        let tool_counts: std::collections::HashMap<String, usize> =
            entries
                .iter()
                .fold(std::collections::HashMap::new(), |mut acc, e| {
                    *acc.entry(e.tool_name.clone()).or_insert(0) += 1;
                    acc
                });

        Ok(HistoryStats {
            total_entries: entries.len(),
            tool_usage: tool_counts,
        })
    }

    fn all_entries(&self) -> Result<Vec<HistoryEntry>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let file = File::open(&self.path)?;
        let reader = BufReader::new(file);
        let mut entries = Vec::new();
        for line in reader.lines() {
            let line = line?;
            if let Ok(entry) = serde_json::from_str::<HistoryEntry>(&line) {
                entries.push(entry);
            }
        }
        Ok(entries)
    }
}

/// History statistics
#[derive(Serialize, Deserialize, Debug)]
pub struct HistoryStats {
    pub total_entries: usize,
    pub tool_usage: std::collections::HashMap<String, usize>,
}
