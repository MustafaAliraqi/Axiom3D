//! Provider-neutral, bounded agent execution.
//!
//! Model providers propose structured tool calls. Only registered deterministic
//! tools execute them, subject to an explicit permission policy and run limits.
//! The core contains no vendor SDK and performs no implicit retries.

use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct TaskId(pub String);

impl TaskId {
    pub fn new(value: impl Into<String>) -> Result<Self, AgentError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(AgentError::EmptyTaskId);
        }
        Ok(Self(value))
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MessageRole {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AgentMessage {
    pub role: MessageRole,
    pub content: String,
    pub tool_call_id: Option<String>,
    pub tool_name: Option<String>,
    #[serde(default)]
    pub tool_calls: Vec<ToolCall>,
}

impl AgentMessage {
    pub fn user(content: impl Into<String>) -> Self {
        Self { role: MessageRole::User, content: content.into(), tool_call_id: None, tool_name: None, tool_calls: Vec::new() }
    }

    pub fn system(content: impl Into<String>) -> Self {
        Self { role: MessageRole::System, content: content.into(), tool_call_id: None, tool_name: None, tool_calls: Vec::new() }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolDescriptor {
    pub name: String,
    pub description: String,
    pub input_contract: String,
    pub requires_confirmation: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolCall {
    pub call_id: String,
    pub name: String,
    /// JSON text is retained at the provider boundary and validated before execution.
    pub input_json: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ToolResult {
    pub call_id: String,
    pub name: String,
    pub output_json: String,
    pub success: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum FinishReason {
    Completed,
    NeedsUserInput,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AgentResponse {
    pub message: String,
    pub tool_calls: Vec<ToolCall>,
    pub finish_reason: FinishReason,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AgentRequest {
    pub task_id: TaskId,
    pub messages: Vec<AgentMessage>,
    pub tools: Vec<ToolDescriptor>,
    pub turn_index: usize,
}

pub trait ModelProvider: Send + Sync {
    fn provider_id(&self) -> &'static str;
    fn generate(&self, request: &AgentRequest) -> Result<AgentResponse, AgentError>;
}

pub trait Tool: Send + Sync {
    fn descriptor(&self) -> ToolDescriptor;
    fn execute(&self, input_json: &str) -> Result<String, AgentError>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AgentError {
    EmptyTaskId,
    EmptyToolName,
    EmptyCallId,
    DuplicateTool(String),
    DuplicateCallId(String),
    InvalidToolInput(String),
    InvalidToolOutput(String),
    PermissionDenied(String),
    ConfirmationRequired(String),
    Cancelled,
    TurnLimitReached,
    ToolCallLimitReached,
    ContextLimitExceeded,
    OutputLimitExceeded,
    ProviderFailure(String),
    ToolFailure(String),
    InvalidJournal(String),
    NoFinalResponse,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeLimits {
    pub max_turns: usize,
    pub max_tool_calls: usize,
    pub max_context_bytes: usize,
    pub max_tool_output_bytes: usize,
}

impl Default for RuntimeLimits {
    fn default() -> Self {
        Self {
            max_turns: 12,
            max_tool_calls: 32,
            max_context_bytes: 128 * 1024,
            max_tool_output_bytes: 256 * 1024,
        }
    }
}

impl RuntimeLimits {
    pub fn validate(&self) -> Result<(), AgentError> {
        if self.max_turns == 0 || self.max_tool_calls == 0
            || self.max_context_bytes == 0 || self.max_tool_output_bytes == 0 {
            return Err(AgentError::ContextLimitExceeded);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct PermissionPolicy {
    allowed_tools: BTreeSet<String>,
    confirmed_tools: BTreeSet<String>,
}

impl PermissionPolicy {
    pub fn deny_all() -> Self { Self::default() }

    pub fn allow_tool(mut self, name: impl Into<String>) -> Self {
        self.allowed_tools.insert(name.into());
        self
    }

    pub fn allow_tools<I, S>(mut self, names: I) -> Self
    where I: IntoIterator<Item = S>, S: Into<String> {
        self.allowed_tools.extend(names.into_iter().map(Into::into));
        self
    }

    pub fn confirm_tool(mut self, name: impl Into<String>) -> Self {
        self.confirmed_tools.insert(name.into());
        self
    }

    pub fn permits(&self, descriptor: &ToolDescriptor) -> Result<(), AgentError> {
        if !self.allowed_tools.contains(&descriptor.name) {
            return Err(AgentError::PermissionDenied(descriptor.name.clone()));
        }
        if descriptor.requires_confirmation && !self.confirmed_tools.contains(&descriptor.name) {
            return Err(AgentError::ConfirmationRequired(descriptor.name.clone()));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum ExecutionState {
    Started,
    Succeeded,
    Failed,
    Denied,
    Interrupted,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ExecutionRecord {
    pub call_id: String,
    pub tool_name: String,
    pub input_json: String,
    pub state: ExecutionState,
    pub output_json: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ExecutionJournal {
    pub records: Vec<ExecutionRecord>,
}

impl ExecutionJournal {
    pub fn to_json(&self) -> Result<String, AgentError> {
        serde_json::to_string_pretty(self).map_err(|error| AgentError::InvalidJournal(error.to_string()))
    }

    pub fn from_json(input: &str) -> Result<Self, AgentError> {
        let journal: Self = serde_json::from_str(input)
            .map_err(|error| AgentError::InvalidJournal(error.to_string()))?;
        journal.validate()?;
        Ok(journal)
    }

    pub fn validate(&self) -> Result<(), AgentError> {
        let mut ids = BTreeSet::new();
        for record in &self.records {
            if record.call_id.trim().is_empty() || record.tool_name.trim().is_empty()
                || !ids.insert(record.call_id.as_str()) {
                return Err(AgentError::InvalidJournal("empty or duplicate execution identifier".into()));
            }
            if serde_json::from_str::<serde_json::Value>(&record.input_json).is_err() {
                return Err(AgentError::InvalidJournal(format!("invalid input JSON for {}", record.call_id)));
            }
            if let Some(output) = &record.output_json {
                serde_json::from_str::<serde_json::Value>(output)
                    .map_err(|_| AgentError::InvalidJournal(format!("invalid output JSON for {}", record.call_id)))?;
            }
            if record.state == ExecutionState::Succeeded && record.output_json.is_none() {
                return Err(AgentError::InvalidJournal(format!("successful call {} has no output", record.call_id)));
            }
        }
        Ok(())
    }

    /// Marks calls that were in flight at process loss. They are never replayed automatically.
    pub fn mark_interrupted(&mut self) -> Vec<String> {
        let mut interrupted = Vec::new();
        for record in &mut self.records {
            if record.state == ExecutionState::Started {
                record.state = ExecutionState::Interrupted;
                record.error = Some("Process stopped before a completion record was persisted".into());
                interrupted.push(record.call_id.clone());
            }
        }
        interrupted
    }

    pub fn contains_call(&self, call_id: &str) -> bool {
        self.records.iter().any(|record| record.call_id == call_id)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunReport {
    pub task_id: TaskId,
    pub final_message: String,
    pub finish_reason: FinishReason,
    pub turns: usize,
    pub tool_calls: usize,
    pub journal: ExecutionJournal,
    pub messages: Vec<AgentMessage>,
}

pub struct AgentRuntime {
    provider: Arc<dyn ModelProvider>,
    tools: BTreeMap<String, Arc<dyn Tool>>,
    permissions: PermissionPolicy,
    limits: RuntimeLimits,
    cancellation: Arc<AtomicBool>,
    journal: ExecutionJournal,
}

impl AgentRuntime {
    pub fn new(
        provider: Arc<dyn ModelProvider>,
        permissions: PermissionPolicy,
        limits: RuntimeLimits,
    ) -> Result<Self, AgentError> {
        limits.validate()?;
        Ok(Self {
            provider,
            tools: BTreeMap::new(),
            permissions,
            limits,
            cancellation: Arc::new(AtomicBool::new(false)),
            journal: ExecutionJournal::default(),
        })
    }

    pub fn cancellation_handle(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cancellation)
    }

    /// Clears a previous cancellation request before an explicitly new run.
    pub fn reset_cancellation(&self) {
        self.cancellation.store(false, Ordering::SeqCst);
    }

    pub fn register_tool(&mut self, tool: Arc<dyn Tool>) -> Result<(), AgentError> {
        let descriptor = tool.descriptor();
        if !valid_tool_name(&descriptor.name) {
            return Err(AgentError::EmptyToolName);
        }
        if descriptor.description.trim().is_empty() || descriptor.input_contract.trim().is_empty() {
            return Err(AgentError::InvalidToolInput("tool descriptor is incomplete".into()));
        }
        if self.tools.contains_key(&descriptor.name) {
            return Err(AgentError::DuplicateTool(descriptor.name));
        }
        self.tools.insert(descriptor.name.clone(), tool);
        Ok(())
    }

    pub fn journal(&self) -> &ExecutionJournal { &self.journal }

    pub fn replace_journal(&mut self, journal: ExecutionJournal) -> Result<(), AgentError> {
        journal.validate()?;
        self.journal = journal;
        Ok(())
    }

    pub fn run(
        &mut self,
        task_id: TaskId,
        mut messages: Vec<AgentMessage>,
    ) -> Result<RunReport, AgentError> {
        if task_id.0.trim().is_empty() { return Err(AgentError::EmptyTaskId); }
        self.journal.validate()?;
        self.check_cancelled()?;
        self.check_context(&messages)?;

        let descriptors: Vec<ToolDescriptor> = self.tools.values().map(|tool| tool.descriptor()).collect();
        let mut total_calls = 0usize;

        for turn in 0..self.limits.max_turns {
            self.check_cancelled()?;
            let request = AgentRequest {
                task_id: task_id.clone(),
                messages: messages.clone(),
                tools: descriptors.clone(),
                turn_index: turn,
            };
            let response = self.provider.generate(&request)
                .map_err(|error| AgentError::ProviderFailure(format!("{}: {error:?}", self.provider.provider_id())))?;
            if response.message.len() > self.limits.max_tool_output_bytes {
                return Err(AgentError::OutputLimitExceeded);
            }
            messages.push(AgentMessage {
                role: MessageRole::Assistant,
                content: response.message.clone(),
                tool_call_id: None,
                tool_name: None,
                tool_calls: response.tool_calls.clone(),
            });
            self.check_context(&messages)?;

            if response.tool_calls.is_empty() {
                if response.finish_reason == FinishReason::NeedsUserInput && response.message.trim().is_empty() {
                    return Err(AgentError::NoFinalResponse);
                }
                return Ok(RunReport {
                    task_id,
                    final_message: response.message,
                    finish_reason: response.finish_reason,
                    turns: turn + 1,
                    tool_calls: total_calls,
                    journal: self.journal.clone(),
                    messages,
                });
            }

            for call in response.tool_calls {
                self.check_cancelled()?;
                if total_calls >= self.limits.max_tool_calls {
                    return Err(AgentError::ToolCallLimitReached);
                }
                total_calls += 1;
                let result = self.execute_call(call)?;
                messages.push(AgentMessage {
                    role: MessageRole::Tool,
                    content: result.output_json,
                    tool_call_id: Some(result.call_id),
                    tool_name: Some(result.name),
                    tool_calls: Vec::new(),
                });
                self.check_context(&messages)?;
            }
        }
        Err(AgentError::TurnLimitReached)
    }

    fn execute_call(&mut self, call: ToolCall) -> Result<ToolResult, AgentError> {
        if call.call_id.trim().is_empty() { return Err(AgentError::EmptyCallId); }
        if self.journal.contains_call(&call.call_id) {
            return Err(AgentError::DuplicateCallId(call.call_id));
        }
        let input: serde_json::Value = serde_json::from_str(&call.input_json)
            .map_err(|error| AgentError::InvalidToolInput(error.to_string()))?;
        let tool = self.tools.get(&call.name).cloned()
            .ok_or_else(|| AgentError::ToolFailure(format!("unknown tool: {}", call.name)))?;
        let descriptor = tool.descriptor();

        if let Err(error) = self.permissions.permits(&descriptor) {
            let output = error_json(&format!("{error:?}"));
            self.journal.records.push(ExecutionRecord {
                call_id: call.call_id.clone(), tool_name: call.name.clone(),
                input_json: call.input_json, state: ExecutionState::Denied,
                output_json: Some(output.clone()), error: Some(format!("{error:?}")),
            });
            return Ok(ToolResult { call_id: call.call_id, name: call.name, output_json: output, success: false });
        }

        self.journal.records.push(ExecutionRecord {
            call_id: call.call_id.clone(), tool_name: call.name.clone(),
            input_json: serde_json::to_string(&input).map_err(|e| AgentError::InvalidToolInput(e.to_string()))?,
            state: ExecutionState::Started, output_json: None, error: None,
        });

        if self.cancellation.load(Ordering::SeqCst) {
            if let Some(record) = self.journal.records.last_mut() {
                record.state = ExecutionState::Interrupted;
                record.error = Some("Cancelled before tool execution".into());
            }
            return Err(AgentError::Cancelled);
        }

        let execution = tool.execute(&call.input_json);
        let record_index = self.journal.records.len() - 1;
        match execution {
            Ok(output) => {
                if output.len() > self.limits.max_tool_output_bytes {
                    let message = "tool output exceeded configured limit".to_owned();
                    let error = error_json(&message);
                    let record = &mut self.journal.records[record_index];
                    record.state = ExecutionState::Failed;
                    record.error = Some(message);
                    record.output_json = Some(error.clone());
                    Ok(ToolResult { call_id: call.call_id, name: call.name, output_json: error, success: false })
                } else {
                    match serde_json::from_str::<serde_json::Value>(&output) {
                        Ok(parsed) => {
                            let normalized = serde_json::to_string(&parsed)
                                .map_err(|error| AgentError::InvalidToolOutput(error.to_string()))?;
                            let record = &mut self.journal.records[record_index];
                            record.state = ExecutionState::Succeeded;
                            record.output_json = Some(normalized.clone());
                            Ok(ToolResult { call_id: call.call_id, name: call.name, output_json: normalized, success: true })
                        }
                        Err(error) => {
                            let message = error.to_string();
                            let record = &mut self.journal.records[record_index];
                            record.state = ExecutionState::Failed;
                            record.error = Some(message.clone());
                            record.output_json = Some(error_json(&message));
                            Err(AgentError::InvalidToolOutput(message))
                        }
                    }
                }
            }
            Err(error) => {
                let message = format!("{error:?}");
                let output = error_json(&message);
                let record = &mut self.journal.records[record_index];
                record.state = ExecutionState::Failed;
                record.error = Some(message);
                record.output_json = Some(output.clone());
                Ok(ToolResult { call_id: call.call_id, name: call.name, output_json: output, success: false })
            }
        }
    }

    fn check_context(&self, messages: &[AgentMessage]) -> Result<(), AgentError> {
        let bytes = messages.iter().map(|message| {
            message.content.len()
                + message.tool_call_id.as_ref().map_or(0, String::len)
                + message.tool_name.as_ref().map_or(0, String::len)
                + message.tool_calls.iter().map(|call| call.call_id.len() + call.name.len() + call.input_json.len()).sum::<usize>()
        }).sum::<usize>();
        if bytes > self.limits.max_context_bytes { return Err(AgentError::ContextLimitExceeded); }
        Ok(())
    }

    fn check_cancelled(&self) -> Result<(), AgentError> {
        if self.cancellation.load(Ordering::SeqCst) { Err(AgentError::Cancelled) } else { Ok(()) }
    }
}

fn valid_tool_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 96
        && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"_-.".contains(&byte))
}

fn error_json(message: &str) -> String {
    serde_json::json!({ "ok": false, "error": message }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct SequenceProvider {
        responses: std::sync::Mutex<Vec<AgentResponse>>,
        calls: AtomicUsize,
        requests: std::sync::Mutex<Vec<AgentRequest>>,
    }
    impl SequenceProvider {
        fn new(responses: Vec<AgentResponse>) -> Self {
            Self { responses: std::sync::Mutex::new(responses), calls: AtomicUsize::new(0), requests: std::sync::Mutex::new(Vec::new()) }
        }
    }
    impl ModelProvider for SequenceProvider {
        fn provider_id(&self) -> &'static str { "test-provider" }
        fn generate(&self, request: &AgentRequest) -> Result<AgentResponse, AgentError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.requests.lock().unwrap().push(request.clone());
            let mut responses = self.responses.lock().unwrap();
            if responses.is_empty() { return Err(AgentError::ProviderFailure("no response".into())); }
            Ok(responses.remove(0))
        }
    }

    struct EchoTool { calls: Arc<AtomicUsize>, requires_confirmation: bool }
    impl Tool for EchoTool {
        fn descriptor(&self) -> ToolDescriptor {
            ToolDescriptor {
                name: "echo".into(), description: "Return supplied JSON".into(),
                input_contract: "Any JSON value".into(),
                requires_confirmation: self.requires_confirmation,
            }
        }
        fn execute(&self, input_json: &str) -> Result<String, AgentError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            Ok(input_json.to_owned())
        }
    }

    fn response(message: &str, tool_calls: Vec<ToolCall>) -> AgentResponse {
        AgentResponse { message: message.into(), tool_calls, finish_reason: FinishReason::Completed }
    }
    fn call(id: &str) -> ToolCall {
        ToolCall { call_id: id.into(), name: "echo".into(), input_json: r#"{"value":7}"#.into() }
    }
    fn runtime(provider: Arc<dyn ModelProvider>, permission: PermissionPolicy) -> AgentRuntime {
        AgentRuntime::new(provider, permission, RuntimeLimits::default()).unwrap()
    }

    #[test]
    fn provider_neutral_runtime_executes_registered_tool_then_finishes() {
        let calls = Arc::new(AtomicUsize::new(0));
        let provider = Arc::new(SequenceProvider::new(vec![
            response("I will inspect.", vec![call("c1")]),
            response("Finished.", vec![]),
        ]));
        let mut runtime = runtime(provider, PermissionPolicy::deny_all().allow_tool("echo"));
        runtime.register_tool(Arc::new(EchoTool { calls: calls.clone(), requires_confirmation: false })).unwrap();
        let report = runtime.run(TaskId::new("task-1").unwrap(), vec![AgentMessage::user("do it")]).unwrap();
        assert_eq!(report.final_message, "Finished.");
        assert_eq!(report.tool_calls, 1);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(report.journal.records[0].state, ExecutionState::Succeeded);
    }

    #[test]
    fn permission_denial_never_executes_tool() {
        let calls = Arc::new(AtomicUsize::new(0));
        let provider = Arc::new(SequenceProvider::new(vec![
            response("Try tool.", vec![call("denied")]),
            response("Cannot proceed.", vec![]),
        ]));
        let mut runtime = runtime(provider, PermissionPolicy::deny_all());
        runtime.register_tool(Arc::new(EchoTool { calls: calls.clone(), requires_confirmation: false })).unwrap();
        let report = runtime.run(TaskId::new("task-2").unwrap(), vec![]).unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert_eq!(report.journal.records[0].state, ExecutionState::Denied);
    }

    #[test]
    fn confirmation_gate_is_separate_from_allow_list() {
        let calls = Arc::new(AtomicUsize::new(0));
        let provider = Arc::new(SequenceProvider::new(vec![response("done", vec![call("confirm")]), response("stopped", vec![])]));
        let mut runtime = runtime(provider, PermissionPolicy::deny_all().allow_tool("echo"));
        runtime.register_tool(Arc::new(EchoTool { calls: calls.clone(), requires_confirmation: true })).unwrap();
        runtime.run(TaskId::new("task-3").unwrap(), vec![]).unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert_eq!(runtime.journal().records[0].state, ExecutionState::Denied);
    }

    #[test]
    fn duplicate_call_ids_are_rejected() {
        let provider = Arc::new(SequenceProvider::new(vec![response("one", vec![call("same")]), response("two", vec![call("same")])]));
        let mut runtime = runtime(provider, PermissionPolicy::deny_all().allow_tool("echo"));
        runtime.register_tool(Arc::new(EchoTool { calls: Arc::new(AtomicUsize::new(0)), requires_confirmation: false })).unwrap();
        assert_eq!(runtime.run(TaskId::new("task-4").unwrap(), vec![]), Err(AgentError::DuplicateCallId("same".into())));
    }

    #[test]
    fn malformed_tool_input_is_rejected_before_execution() {
        let provider = Arc::new(SequenceProvider::new(vec![response("call", vec![ToolCall {
            call_id: "bad-json".into(), name: "echo".into(), input_json: "{".into(),
        }])]));
        let mut runtime = runtime(provider, PermissionPolicy::deny_all().allow_tool("echo"));
        runtime.register_tool(Arc::new(EchoTool { calls: Arc::new(AtomicUsize::new(0)), requires_confirmation: false })).unwrap();
        assert!(matches!(runtime.run(TaskId::new("task-5").unwrap(), vec![]), Err(AgentError::InvalidToolInput(_))));
    }

    #[test]
    fn context_and_turn_limits_stop_unbounded_runs() {
        let provider = Arc::new(SequenceProvider::new(vec![response("x", vec![])]));
        let limits = RuntimeLimits { max_context_bytes: 2, ..RuntimeLimits::default() };
        let mut runtime = AgentRuntime::new(provider, PermissionPolicy::deny_all(), limits).unwrap();
        assert_eq!(runtime.run(TaskId::new("task-6").unwrap(), vec![AgentMessage::user("too long")]), Err(AgentError::ContextLimitExceeded));
    }

    #[test]
    fn cancellation_is_observable_before_provider_call() {
        let provider = Arc::new(SequenceProvider::new(vec![response("unused", vec![])]));
        let mut runtime = runtime(provider, PermissionPolicy::deny_all());
        runtime.cancellation_handle().store(true, Ordering::SeqCst);
        assert_eq!(runtime.run(TaskId::new("task-7").unwrap(), vec![]), Err(AgentError::Cancelled));
    }

    #[test]
    fn journal_round_trip_and_interrupted_calls_are_not_replayed() {
        let mut journal = ExecutionJournal { records: vec![ExecutionRecord {
            call_id: "pending".into(), tool_name: "echo".into(), input_json: r#"{"x":1}"#.into(),
            state: ExecutionState::Started, output_json: None, error: None,
        }] };
        let decoded = ExecutionJournal::from_json(&journal.to_json().unwrap()).unwrap();
        assert_eq!(decoded, journal);
        let interrupted = journal.mark_interrupted();
        assert_eq!(interrupted, vec!["pending"]);
        assert!(journal.contains_call("pending"));
        assert_eq!(journal.records[0].state, ExecutionState::Interrupted);
    }

    #[test]
    fn rejects_duplicate_tool_registration_and_invalid_names() {
        let provider = Arc::new(SequenceProvider::new(vec![]));
        let mut runtime = runtime(provider, PermissionPolicy::deny_all());
        let tool = Arc::new(EchoTool { calls: Arc::new(AtomicUsize::new(0)), requires_confirmation: false });
        runtime.register_tool(tool.clone()).unwrap();
        assert_eq!(runtime.register_tool(tool), Err(AgentError::DuplicateTool("echo".into())));
        assert!(!valid_tool_name("bad tool"));
    }

    #[test]
    fn tool_output_must_be_valid_json() {
        struct BadTool;
        impl Tool for BadTool {
            fn descriptor(&self) -> ToolDescriptor {
                ToolDescriptor { name: "bad".into(), description: "bad".into(), input_contract: "json".into(), requires_confirmation: false }
            }
            fn execute(&self, _input: &str) -> Result<String, AgentError> { Ok("not-json".into()) }
        }
        let provider = Arc::new(SequenceProvider::new(vec![response("call", vec![ToolCall {
            call_id: "bad-output".into(), name: "bad".into(), input_json: "{}".into(),
        }])]));
        let mut runtime = runtime(provider, PermissionPolicy::deny_all().allow_tool("bad"));
        runtime.register_tool(Arc::new(BadTool)).unwrap();
        assert!(matches!(runtime.run(TaskId::new("task-8").unwrap(), vec![]), Err(AgentError::InvalidToolOutput(_))));
    }


    #[test]
    fn assistant_tool_calls_are_preserved_for_the_next_provider_turn() {
        let provider = Arc::new(SequenceProvider::new(vec![
            response("working", vec![ToolCall {
                call_id: "call-1".into(), name: "echo".into(), input_json: r#"{"value":7}"#.into(),
            }]),
            response("finished", vec![]),
        ]));
        let mut runtime = runtime(provider.clone(), PermissionPolicy::deny_all().allow_tool("echo"));
        runtime.register_tool(Arc::new(EchoTool {
            calls: Arc::new(AtomicUsize::new(0)),
            requires_confirmation: false,
        })).unwrap();
        runtime.run(TaskId::new("tool-history").unwrap(), vec![AgentMessage::user("use echo")]).unwrap();

        let requests = provider.requests.lock().unwrap();
        let second_turn = &requests[1];
        let assistant = second_turn.messages.iter().find(|message| message.role == MessageRole::Assistant).unwrap();
        assert_eq!(assistant.tool_calls.len(), 1);
        assert_eq!(assistant.tool_calls[0].call_id, "call-1");
        assert_eq!(assistant.tool_calls[0].input_json, r#"{"value":7}"#);
        assert!(second_turn.messages.iter().any(|message| message.role == MessageRole::Tool
            && message.tool_call_id.as_deref() == Some("call-1")));
    }

    #[test]
    fn journal_rejects_duplicate_ids() {
        let record = ExecutionRecord {
            call_id: "x".into(), tool_name: "echo".into(), input_json: "{}".into(),
            state: ExecutionState::Failed, output_json: None, error: Some("failed".into()),
        };
        let journal = ExecutionJournal { records: vec![record.clone(), record] };
        assert!(matches!(journal.validate(), Err(AgentError::InvalidJournal(_))));
    }
}
