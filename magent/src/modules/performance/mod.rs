//! Performance module — memory, disk, startup, and CPU optimization

pub mod disk_analyze;
pub mod memclean;
pub mod startup;

use crate::modules::Module;
use crate::tools::Tool;

/// Performance optimization module
pub struct PerformanceModule {
    memclean: memclean::MemCleanTool,
    disk_analyze: disk_analyze::DiskAnalyzeTool,
    startup: startup::StartupTool,
}

impl PerformanceModule {
    pub fn new() -> Self {
        Self {
            memclean: memclean::MemCleanTool::new(),
            disk_analyze: disk_analyze::DiskAnalyzeTool::new(),
            startup: startup::StartupTool::new(),
        }
    }
}

impl Module for PerformanceModule {
    fn name(&self) -> &str {
        "performance"
    }

    fn description(&self) -> &str {
        "性能优化：内存清理、磁盘分析、启动项管理、CPU监控"
    }

    fn boxed_tools(&self) -> Vec<Box<dyn Tool>> {
        vec![
            Box::new(memclean::MemCleanTool::new()),
            Box::new(disk_analyze::DiskAnalyzeTool::new()),
            Box::new(startup::StartupTool::new()),
        ]
    }
}
