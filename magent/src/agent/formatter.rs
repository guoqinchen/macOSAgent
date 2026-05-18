//! Formatter — friendly output formatting or JSON serialization

use crate::cli::CliOptions;
use console::Style;

/// Format the agent's output based on CLI options
pub fn format_output(content: &str, opts: &CliOptions) -> String {
    if opts.json {
        format_json_output(content)
    } else {
        format_friendly_output(content)
    }
}

/// Format output as friendly terminal text with colors and emoji
fn format_friendly_output(content: &str) -> String {
    let green = Style::new().green().bold();
    let yellow = Style::new().yellow().bold();
    let red = Style::new().red().bold();
    let cyan = Style::new().cyan();
    let bold = Style::new().bold();

    let mut output = String::new();

    // Add a header line
    output.push_str(&format!(
        "{} {}\n",
        green.apply_to("✦"),
        bold.apply_to("magent")
    ));
    output.push_str(&format!("{}\n", "─".repeat(50)));

    // Process content lines and add styling
    for line in content.lines() {
        let styled_line = style_line(line, &green, &yellow, &red, &cyan, &bold);
        output.push_str(&styled_line);
        output.push('\n');
    }

    output
}

/// Style a single line of output
fn style_line(
    line: &str,
    green: &Style,
    yellow: &Style,
    red: &Style,
    cyan: &Style,
    bold: &Style,
) -> String {
    // Highlight success indicators
    if line.contains("✅") || line.contains("成功") || line.contains("正常") {
        return green.apply_to(line).to_string();
    }
    // Highlight warnings
    if line.contains("⚠️") || line.contains("警告") || line.contains("注意") {
        return yellow.apply_to(line).to_string();
    }
    // Highlight errors
    if line.contains("❌") || line.contains("错误") || line.contains("失败") {
        return red.apply_to(line).to_string();
    }
    // Highlight tool names and commands
    if line.starts_with('`') || line.contains('`') {
        let parts: Vec<String> = line
            .split('`')
            .enumerate()
            .map(|(i, part)| {
                if i % 2 == 1 {
                    cyan.apply_to(part).to_string()
                } else {
                    part.to_string()
                }
            })
            .collect();
        return parts.join("");
    }
    // Highlight bold markers
    if line.contains("**") {
        let parts: Vec<String> = line
            .split("**")
            .enumerate()
            .map(|(i, part)| {
                if i % 2 == 1 {
                    bold.apply_to(part).to_string()
                } else {
                    part.to_string()
                }
            })
            .collect();
        return parts.join("");
    }

    line.to_string()
}

/// Format output as structured JSON
fn format_json_output(content: &str) -> String {
    // Try to parse content as JSON for rich output
    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(content) {
        let json_output = serde_json::json!({
            "success": true,
            "data": parsed,
            "message": "Agent completed successfully"
        });
        return serde_json::to_string_pretty(&json_output).unwrap_or_else(|_| content.to_string());
    }

    let json_output = serde_json::json!({
        "success": true,
        "data": {
            "content": content,
        },
        "message": "Agent completed successfully"
    });
    serde_json::to_string_pretty(&json_output).unwrap_or_else(|_| {
        format!(
            r#"{{"success": true, "data": {{"content": {}}}, "message": "Agent completed successfully"}}"#,
            serde_json::Value::String(content.to_string())
        )
    })
}

/// Format an error as JSON output
pub fn format_error_output(error: &str, json: bool) -> String {
    if json {
        let json_output = serde_json::json!({
            "success": false,
            "data": null,
            "message": error
        });
        serde_json::to_string_pretty(&json_output).unwrap_or_default()
    } else {
        let red = Style::new().red().bold();
        format!("{} {}", red.apply_to("❌"), error)
    }
}
