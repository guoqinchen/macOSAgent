//! Troubleshoot module — log analysis, diagnostics, and repair

pub mod diagnostics;
pub mod log_analyzer;
pub mod repair;

use crate::modules::Module;
use crate::tools::Tool;

/// Troubleshoot module aggregates log analysis + diagnostics + repair tools
pub struct TroubleshootModule {
    log_analyzer: log_analyzer::LogAnalyzerTool,
    diagnostics: diagnostics::DiagnosticsTool,
    repair: repair::RepairTool,
}

impl TroubleshootModule {
    /// Create a new TroubleshootModule with all its tools
    pub fn new() -> Self {
        Self {
            log_analyzer: log_analyzer::LogAnalyzerTool::new(),
            diagnostics: diagnostics::DiagnosticsTool::new(),
            repair: repair::RepairTool::new(),
        }
    }
}

impl Module for TroubleshootModule {
    fn name(&self) -> &str {
        "troubleshoot"
    }

    fn description(&self) -> &str {
        "故障排查：系统日志分析、智能诊断、修复建议"
    }

    fn boxed_tools(&self) -> Vec<Box<dyn Tool>> {
        vec![
            Box::new(log_analyzer::LogAnalyzerTool::new()),
            Box::new(diagnostics::DiagnosticsTool::new()),
            Box::new(repair::RepairTool::new()),
        ]
    }
}
