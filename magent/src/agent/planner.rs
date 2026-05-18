//! Planner — builds system prompt and orchestrates LLM calls for tool selection

use crate::modules::ModuleRegistry;

/// Planner constructs the system prompt (with tool list schema) and
/// provides helper functions for LLM interaction
pub struct Planner;

impl Planner {
    /// Build the system prompt containing the tool list and usage instructions
    pub fn build_system_prompt(registry: &ModuleRegistry) -> String {
        let tool_schemas = registry.all_tool_schemas();
        let module_list = registry.all_modules();

        let mut prompt = String::from(
            "你是 magent，一个 AI 驱动的 macOS 系统管理助手。你可以帮助用户管理系统应用、文件、进程、权限，以及诊断和修复系统问题。\n\n\
             ## 可用模块\n\n",
        );

        for module in module_list {
            prompt.push_str(&format!(
                "- **{}**: {}\n",
                module.name(),
                module.description()
            ));
        }

        prompt.push_str("\n## 可用工具\n\n");

        for schema in &tool_schemas {
            prompt.push_str(&format!(
                "### {}\n{}\n参数: {}\n\n",
                schema.name,
                schema.description,
                serde_json::to_string_pretty(&schema.parameters).unwrap_or_default()
            ));
        }

        prompt.push_str(
            "## 使用规则\n\n\
             1. 根据用户需求选择最合适的工具\n\
             2. 一次可以调用多个工具\n\
             3. 调用工具后，分析返回结果并给出友好的中文回答\n\
             4. 如果操作有风险，提醒用户\n\
             5. 不要编造不存在的工具\n\
             6. 如果用户请求不明确，给出建议而非猜测\n\n\
             ## 输出格式\n\n\
             - 使用 emoji 让输出更友好\n\
             - 使用中文回答\n\
             - 关键信息加粗显示",
        );

        prompt
    }
}
