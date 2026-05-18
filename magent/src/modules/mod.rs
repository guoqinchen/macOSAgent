//! Modules module — Module trait, ModuleRegistry, and business module implementations

pub mod performance;
pub mod security;
pub mod system_mgmt;
pub mod system_usage;
pub mod toolchain;
pub mod troubleshoot;

use std::collections::HashMap;

use crate::llm::types::ToolSchema;
use crate::tools::Tool;

/// Module trait — each module aggregates a group of related tools
pub trait Module: Send + Sync {
    /// Module unique identifier (e.g., "system_usage")
    fn name(&self) -> &str;

    /// Human-readable module description (used in system prompt)
    fn description(&self) -> &str;

    /// All tools provided by this module (owned boxed versions for registry)
    fn boxed_tools(&self) -> Vec<Box<dyn Tool>>;
}

/// Module registry — stores and retrieves modules and their tools
pub struct ModuleRegistry {
    modules: HashMap<String, Box<dyn Module>>,
    tools: HashMap<String, Box<dyn Tool>>,
}

impl ModuleRegistry {
    /// Create a new empty module registry
    pub fn new() -> Self {
        Self {
            modules: HashMap::new(),
            tools: HashMap::new(),
        }
    }

    /// Create a registry with all default MVP modules registered
    pub fn new_with_defaults() -> Self {
        let mut registry = Self::new();
        registry.register(Box::new(system_usage::SystemUsageModule::new()));
        registry.register(Box::new(system_mgmt::SystemMgmtModule::new()));
        registry.register(Box::new(troubleshoot::TroubleshootModule::new()));
        registry.register(Box::new(performance::PerformanceModule::new()));
        registry.register(Box::new(security::SecurityModule::new()));
        registry.register(Box::new(toolchain::ToolchainModule::new()));
        registry
    }

    /// Register a module and index all its tools
    pub fn register(&mut self, module: Box<dyn Module>) {
        let tools = module.boxed_tools();
        for tool in tools {
            self.tools.insert(tool.name().to_string(), tool);
        }
        self.modules.insert(module.name().to_string(), module);
    }

    /// Find a tool by name
    pub fn find_tool(&self, name: &str) -> Option<&dyn Tool> {
        self.tools.get(name).map(|t| t.as_ref())
    }

    /// Get all tool schemas for LLM function calling
    pub fn all_tool_schemas(&self) -> Vec<ToolSchema> {
        self.tools
            .values()
            .map(|tool| ToolSchema {
                name: tool.name().to_string(),
                description: tool.description().to_string(),
                parameters: tool.parameters_schema(),
            })
            .collect()
    }

    /// Get all registered modules
    pub fn all_modules(&self) -> Vec<&dyn Module> {
        self.modules.values().map(|m| m.as_ref()).collect()
    }

    /// Get all registered tools as a slice
    pub fn tools(&self) -> Vec<&dyn Tool> {
        self.tools.values().map(|t| t.as_ref()).collect()
    }
}

impl Default for ModuleRegistry {
    fn default() -> Self {
        Self::new_with_defaults()
    }
}
