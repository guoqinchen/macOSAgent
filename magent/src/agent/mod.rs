//! Agent module — Agent Loop orchestration

pub mod executor;
pub mod formatter;
pub mod planner;

use anyhow::Result;

use crate::cli::CliOptions;
use crate::config::AppConfig;
use crate::history::HistoryLog;
use crate::llm::{self, LlmClient};
use crate::modules::ModuleRegistry;

use self::executor::Executor;
use self::planner::Planner;
use self::formatter::format_output;

/// Maximum number of Agent Loop iterations to prevent infinite loops
const MAX_ITERATIONS: usize = 10;

/// Agent orchestrates the full Agent Loop:
/// build system prompt → call LLM → route tool calls → loop → format output
pub struct Agent {
    #[allow(dead_code)]
    config: AppConfig,
    llm: Box<dyn LlmClient>,
    registry: ModuleRegistry,
    history: HistoryLog,
}

impl Agent {
    /// Create a new Agent from the application configuration
    pub fn new(config: AppConfig) -> Result<Self> {
        config.validate()?;
        let llm = llm::create_client(&config)?;
        let registry = ModuleRegistry::new_with_defaults();
        let history = HistoryLog::new()?;
        Ok(Self {
            config,
            llm,
            registry,
            history,
        })
    }

    /// Run the Agent Loop with a user query and CLI options
    pub async fn run(&self, query: String, opts: &CliOptions) -> Result<String> {
        let system_prompt = Planner::build_system_prompt(&self.registry);
        let tool_schemas = self.registry.all_tool_schemas();

        let mut messages = vec![
            crate::llm::types::Message::system(&system_prompt),
            crate::llm::types::Message::user(&query),
        ];

        let mut iteration = 0;
        let mut final_content = String::new();
        let mut stopped_normally = false;

        while iteration < MAX_ITERATIONS {
            iteration += 1;
            eprintln!(
                "[magent] Agent Loop iteration {}/{}",
                iteration, MAX_ITERATIONS
            );

            // Call LLM
            let response = self
                .llm
                .chat(messages.clone(), tool_schemas.clone())
                .await?;

            eprintln!(
                "[magent] LLM response: finish_reason={:?}, tokens={}",
                response.finish_reason, response.usage.total_tokens
            );

            // Add assistant message to conversation
            messages.push(response.message.clone());

            // Check if LLM wants to call tools
            match response.finish_reason {
                crate::llm::types::FinishReason::Stop => {
                    // LLM is done — extract final content
                    final_content = response.message.content.clone();
                    stopped_normally = true;
                    break;
                }
                crate::llm::types::FinishReason::ToolCall => {
                    // Process tool calls
                    if let Some(tool_calls) = &response.message.tool_calls {
                        for tc in tool_calls {
                            eprintln!("[magent] Tool call: {}({})", tc.name, tc.arguments);

                            // Execute the tool
                            let tool_result = Executor::execute_tool_call(
                                &self.registry,
                                tc,
                                opts,
                            )?;

                            // Log to history
                            let confirmed = if tool_result.metadata
                                .as_ref()
                                .and_then(|m| m.get("cancelled"))
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false)
                            {
                                false
                            } else {
                                !tool_result.is_error
                            };
                            self.history.append(crate::history::HistoryEntry {
                                timestamp: chrono::Utc::now().to_rfc3339(),
                                query: query.clone(),
                                tool_name: tc.name.clone(),
                                tool_args: tc.arguments.clone(),
                                result: tool_result.content.clone(),
                                confirmed,
                            })?;

                            // Add tool result to conversation
                            let tool_msg = crate::llm::types::Message::tool_result(
                                &tc.id,
                                &tool_result.content,
                            );
                            messages.push(tool_msg);
                        }
                    }
                }
                crate::llm::types::FinishReason::ContentFilter => {
                    final_content = "⚠️ LLM 输出被内容过滤器拦截，请修改查询后重试。".to_string();
                    stopped_normally = true;
                    break;
                }
            }
        }

        if !stopped_normally && iteration >= MAX_ITERATIONS {
            final_content = "⚠️ Agent Loop 达到最大迭代次数，操作可能未完成。".to_string();
        }

        // Format and return output
        let output = format_output(&final_content, opts);
        Ok(output)
    }
}
