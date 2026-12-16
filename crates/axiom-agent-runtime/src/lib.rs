//! Provider-neutral contracts. Model SDKs must not leak into deterministic core.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TaskId(pub String);
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolCall { pub name: String, pub input_json: String }
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolResult { pub call_id: String, pub output_json: String, pub success: bool }
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AgentError {
    EmptyTaskId, EmptyToolName, PermissionDenied, Cancelled,
    ProviderFailure(String), ToolFailure(String),
}
pub trait Tool {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn execute(&self, input_json: &str) -> Result<String, AgentError>;
}
pub trait ModelProvider {
    fn provider_id(&self) -> &'static str;
    fn generate(&self, prompt: &str) -> Result<String, AgentError>;
}
