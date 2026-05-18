//! Security module — privacy audit, firewall, security events, and file encryption

pub mod file_vault;
pub mod firewall;
pub mod privacy_audit;
pub mod security_events;

use crate::modules::Module;
use crate::tools::Tool;

/// Security module — privacy audit, firewall management, security events, file encryption
pub struct SecurityModule;

impl SecurityModule {
    pub fn new() -> Self {
        Self
    }
}

impl Module for SecurityModule {
    fn name(&self) -> &str {
        "security"
    }

    fn description(&self) -> &str {
        "安全防护：隐私审计、防火墙状态、安全事件查看、文件加密"
    }

    fn boxed_tools(&self) -> Vec<Box<dyn Tool>> {
        vec![
            Box::new(privacy_audit::PrivacyAuditTool::new()),
            Box::new(firewall::FirewallTool::new()),
            Box::new(security_events::SecurityEventsTool::new()),
            Box::new(file_vault::FileVaultTool::new()),
        ]
    }
}
