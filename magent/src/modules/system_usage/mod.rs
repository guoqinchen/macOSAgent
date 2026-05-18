//! System Usage module — app management and file operations

pub mod app_manager;
pub mod file_ops;

use crate::modules::Module;
use crate::tools::Tool;

/// System Usage module aggregates app management + file operation tools
pub struct SystemUsageModule {
    app_manager: app_manager::AppManagerTool,
    file_ops: file_ops::FileOpsTool,
}

impl SystemUsageModule {
    /// Create a new SystemUsageModule with all its tools
    pub fn new() -> Self {
        Self {
            app_manager: app_manager::AppManagerTool::new(),
            file_ops: file_ops::FileOpsTool::new(),
        }
    }
}

impl Module for SystemUsageModule {
    fn name(&self) -> &str {
        "system_usage"
    }

    fn description(&self) -> &str {
        "系统使用管理：应用列表/搜索/安装/卸载，文件浏览/搜索/复制/移动/删除"
    }

    fn boxed_tools(&self) -> Vec<Box<dyn Tool>> {
        vec![
            Box::new(app_manager::AppManagerTool::new()),
            Box::new(file_ops::FileOpsTool::new()),
        ]
    }
}
