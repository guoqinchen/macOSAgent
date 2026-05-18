//! System Management module — process management and permission detection

pub mod permissions;
pub mod process;

use crate::modules::Module;
use crate::tools::Tool;

/// System Management module aggregates process management + permissions tools
pub struct SystemMgmtModule {
    process: process::ProcessTool,
    permissions: permissions::PermissionsTool,
}

impl SystemMgmtModule {
    /// Create a new SystemMgmtModule with all its tools
    pub fn new() -> Self {
        Self {
            process: process::ProcessTool::new(),
            permissions: permissions::PermissionsTool::new(),
        }
    }
}

impl Module for SystemMgmtModule {
    fn name(&self) -> &str {
        "system_mgmt"
    }

    fn description(&self) -> &str {
        "系统管理：进程列表/终止/资源监控，权限检测/引导授权"
    }

    fn boxed_tools(&self) -> Vec<Box<dyn Tool>> {
        vec![
            Box::new(process::ProcessTool::new()),
            Box::new(permissions::PermissionsTool::new()),
        ]
    }
}
