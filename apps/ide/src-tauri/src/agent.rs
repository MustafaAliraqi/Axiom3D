use axiom_agent_runtime::{
    AgentError, AgentMessage, AgentRuntime, AgentRequest, AgentResponse, FinishReason,
    ModelProvider, PermissionPolicy, RuntimeLimits, TaskId, Tool, ToolCall, ToolDescriptor,
};
use reqwest::blocking::Client;
use serde_json::{json, Value};
use std::{
    env,
    io::Read,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const MAX_PROVIDER_RESPONSE_BYTES: usize = 2 * 1024 * 1024;

struct OpenAiCompatibleProvider {
    client: Client,
    base_url: String,
    api_key: String,
    model: String,
}

impl OpenAiCompatibleProvider {
    fn from_environment() -> Result<Self, String> {
        let base_url = env::var("AXIOM3D_API_BASE_URL")
            .unwrap_or_else(|_| "https://api.openai.com/v1".to_owned());
        let parsed = reqwest::Url::parse(&base_url)
            .map_err(|error| format!("AXIOM3D_API_BASE_URL is invalid: {error}"))?;
        let host = parsed.host_str().unwrap_or_default();
        if host.is_empty() || !parsed.username().is_empty() || parsed.password().is_some()
            || parsed.query().is_some() || parsed.fragment().is_some() {
            return Err("AXIOM3D_API_BASE_URL must be a host URL without embedded credentials, query or fragment.".into());
        }
        let loopback = matches!(host, "localhost" | "127.0.0.1" | "::1");
        if parsed.scheme() != "https" && !(parsed.scheme() == "http" && loopback) {
            return Err("The model endpoint must use HTTPS; plain HTTP is allowed only for localhost.".into());
        }
        let api_key = match env::var("AXIOM3D_API_KEY") {
            Ok(value) if !value.trim().is_empty() => value,
            _ if loopback => "local".to_owned(),
            _ => return Err("Set AXIOM3D_API_KEY in the environment before launching Axiom3D.".into()),
        };
        let model = env::var("AXIOM3D_MODEL")
            .map_err(|_| "Set AXIOM3D_MODEL to the model identifier supported by your endpoint.")?;
        if model.trim().is_empty() {
            return Err("AXIOM3D_MODEL cannot be empty.".into());
        }
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(90))
            .build()
            .map_err(|error| format!("Could not initialize model HTTP client: {error}"))?;
        Ok(Self {
            client,
            base_url: base_url.trim_end_matches('/').to_owned(),
            api_key,
            model,
        })
    }
}

impl ModelProvider for OpenAiCompatibleProvider {
    fn provider_id(&self) -> &'static str {
        "openai-compatible"
    }

    fn generate(&self, request: &AgentRequest) -> Result<AgentResponse, AgentError> {
        let mut messages = Vec::with_capacity(request.messages.len());
        for message in &request.messages {
            let value = match &message.role {
                axiom_agent_runtime::MessageRole::System =>
                    json!({"role":"system","content":message.content}),
                axiom_agent_runtime::MessageRole::User =>
                    json!({"role":"user","content":message.content}),
                axiom_agent_runtime::MessageRole::Tool =>
                    json!({
                        "role":"tool",
                        "tool_call_id":message.tool_call_id,
                        "name":message.tool_name,
                        "content":message.content
                    }),
                axiom_agent_runtime::MessageRole::Assistant => {
                    let mut value = json!({"role":"assistant","content":message.content});
                    if !message.tool_calls.is_empty() {
                        value["tool_calls"] = Value::Array(message.tool_calls.iter().map(|call| {
                            json!({
                                "id":call.call_id,
                                "type":"function",
                                "function":{"name":call.name,"arguments":call.input_json}
                            })
                        }).collect());
                    }
                    value
                }
            };
            messages.push(value);
        }

        let mut body = json!({"model":self.model,"messages":messages});
        if !request.tools.is_empty() {
            let mut tools = Vec::with_capacity(request.tools.len());
            for descriptor in &request.tools {
                let parameters: Value = serde_json::from_str(&descriptor.input_contract)
                    .map_err(|error| AgentError::ProviderFailure(format!(
                        "invalid JSON schema for tool {}: {error}", descriptor.name
                    )))?;
                tools.push(json!({
                    "type":"function",
                    "function":{
                        "name":descriptor.name,
                        "description":descriptor.description,
                        "parameters":parameters
                    }
                }));
            }
            body["tools"] = Value::Array(tools);
            body["tool_choice"] = json!("auto");
        }

        let endpoint = format!("{}/chat/completions", self.base_url);
        let response = self.client.post(endpoint)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .map_err(|error| AgentError::ProviderFailure(format!("HTTP request failed: {error}")))?;
        let status = response.status();
        if response.content_length().is_some_and(|length| length > MAX_PROVIDER_RESPONSE_BYTES as u64) {
            return Err(AgentError::ProviderFailure(format!(
                "provider response exceeds the {} byte limit", MAX_PROVIDER_RESPONSE_BYTES
            )));
        }
        let mut limited = response.take((MAX_PROVIDER_RESPONSE_BYTES + 1) as u64);
        let mut response_bytes = Vec::new();
        limited.read_to_end(&mut response_bytes)
            .map_err(|error| AgentError::ProviderFailure(format!("could not read provider response: {error}")))?;
        if response_bytes.len() > MAX_PROVIDER_RESPONSE_BYTES {
            return Err(AgentError::ProviderFailure(format!(
                "provider response exceeds the {} byte limit", MAX_PROVIDER_RESPONSE_BYTES
            )));
        }
        let text = String::from_utf8(response_bytes)
            .map_err(|error| AgentError::ProviderFailure(format!("provider response is not UTF-8: {error}")))?;
        let payload: Value = serde_json::from_str(&text)
            .map_err(|error| AgentError::ProviderFailure(format!("provider returned non-JSON HTTP {status}: {error}")))?;
        if !status.is_success() {
            let detail = payload.pointer("/error/message").and_then(Value::as_str)
                .unwrap_or("provider returned an error");
            return Err(AgentError::ProviderFailure(format!("HTTP {status}: {detail}")));
        }

        let message = payload.pointer("/choices/0/message")
            .ok_or_else(|| AgentError::ProviderFailure("response has no choices[0].message".into()))?;
        let content = message.get("content").and_then(Value::as_str).unwrap_or_default().to_owned();
        let mut tool_calls = Vec::new();
        if let Some(calls) = message.get("tool_calls").and_then(Value::as_array) {
            for call in calls {
                let call_id = call.get("id").and_then(Value::as_str).unwrap_or_default();
                let function = call.get("function").ok_or_else(|| {
                    AgentError::ProviderFailure("tool call has no function object".into())
                })?;
                let name = function.get("name").and_then(Value::as_str).unwrap_or_default();
                let arguments = function.get("arguments").ok_or_else(|| {
                    AgentError::ProviderFailure(format!("tool call {call_id} has no arguments"))
                })?;
                let input_json = match arguments {
                    Value::String(value) => value.clone(),
                    value => serde_json::to_string(value)
                        .map_err(|error| AgentError::ProviderFailure(error.to_string()))?,
                };
                if call_id.is_empty() || name.is_empty() {
                    return Err(AgentError::ProviderFailure("provider returned a tool call with an empty id or name".into()));
                }
                tool_calls.push(ToolCall { call_id: call_id.to_owned(), name: name.to_owned(), input_json });
            }
        }
        let finish_reason = match payload.pointer("/choices/0/finish_reason").and_then(Value::as_str) {
            Some("tool_calls") if !tool_calls.is_empty() => FinishReason::NeedsUserInput,
            Some("stop") => FinishReason::Completed,
            Some("length") => FinishReason::NeedsUserInput,
            Some(other) => return Err(AgentError::ProviderFailure(format!("unsupported finish reason: {other}"))),
            None if !tool_calls.is_empty() => FinishReason::NeedsUserInput,
            None => return Err(AgentError::ProviderFailure("provider response has no finish_reason".into())),
        };
        Ok(AgentResponse { message: content, tool_calls, finish_reason })
    }
}

#[derive(Clone, Copy)]
enum SceneAction {
    Inspect,
    AddPrimitive,
    MovePrimitive,
}

struct SceneTool {
    scene: Arc<Mutex<Value>>,
    action: SceneAction,
}

impl SceneTool {
    fn schema(&self) -> &'static str {
        match self.action {
            SceneAction::Inspect => r#"{"type":"object","properties":{},"additionalProperties":false}"#,
            SceneAction::AddPrimitive => r#"{"type":"object","properties":{"name":{"type":"string","minLength":1,"maxLength":80},"kind":{"type":"string","enum":["cube","sphere","plane"]},"translation":{"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3},"scale":{"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3}},"required":["name","kind"],"additionalProperties":false}"#,
            SceneAction::MovePrimitive => r#"{"type":"object","properties":{"id":{"type":"string"},"translation":{"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3}},"required":["id","translation"],"additionalProperties":false}"#,
        }
    }

    fn name(&self) -> &'static str {
        match self.action {
            SceneAction::Inspect => "scene.inspect",
            SceneAction::AddPrimitive => "scene.add_primitive",
            SceneAction::MovePrimitive => "scene.move_primitive",
        }
    }

    fn description(&self) -> &'static str {
        match self.action {
            SceneAction::Inspect => "Read the current Axiom preview scene and its node IDs, primitive kinds and transforms.",
            SceneAction::AddPrimitive => "Add a cube, sphere or plane preview primitive to the current scene.",
            SceneAction::MovePrimitive => "Set the world-space translation of an existing preview node by its exact node ID.",
        }
    }
}

fn vector3(input: Option<&Value>, field: &str, default: [f64; 3]) -> Result<[f64; 3], AgentError> {
    let Some(value) = input else { return Ok(default) };
    let values = value.as_array().ok_or_else(|| AgentError::ToolFailure(format!("{field} must be a 3-number array")))?;
    if values.len() != 3 {
        return Err(AgentError::ToolFailure(format!("{field} must contain exactly three numbers")));
    }
    let mut result = [0.0; 3];
    for (index, value) in values.iter().enumerate() {
        let number = value.as_f64().ok_or_else(|| AgentError::ToolFailure(format!("{field}[{index}] must be numeric")))?;
        if !number.is_finite() {
            return Err(AgentError::ToolFailure(format!("{field}[{index}] must be finite")));
        }
        result[index] = number;
    }
    Ok(result)
}

impl Tool for SceneTool {
    fn descriptor(&self) -> ToolDescriptor {
        ToolDescriptor {
            name: self.name().to_owned(),
            description: self.description().to_owned(),
            input_contract: self.schema().to_owned(),
            requires_confirmation: false,
        }
    }

    fn execute(&self, input_json: &str) -> Result<String, AgentError> {
        let input: Value = serde_json::from_str(input_json)
            .map_err(|error| AgentError::InvalidToolInput(error.to_string()))?;
        let mut scene = self.scene.lock()
            .map_err(|_| AgentError::ToolFailure("scene lock is poisoned".into()))?;
        match self.action {
            SceneAction::Inspect => serde_json::to_string(&*scene)
                .map_err(|error| AgentError::ToolFailure(error.to_string())),
            SceneAction::AddPrimitive => {
                let name = input.get("name").and_then(Value::as_str).unwrap_or_default().trim();
                let kind = input.get("kind").and_then(Value::as_str).unwrap_or_default();
                if name.is_empty() || name.len() > 80 {
                    return Err(AgentError::ToolFailure("primitive name must contain 1..80 characters".into()));
                }
                if !matches!(kind, "cube" | "sphere" | "plane") {
                    return Err(AgentError::ToolFailure("kind must be cube, sphere or plane".into()));
                }
                let translation = vector3(input.get("translation"), "translation", [0.0, 0.6, 0.0])?;
                let scale = vector3(input.get("scale"), "scale", [1.0, 1.0, 1.0])?;
                if scale.iter().any(|component| component.abs() < 1e-9) {
                    return Err(AgentError::ToolFailure("scale components must be non-zero".into()));
                }
                let nodes = scene.get_mut("nodes").and_then(Value::as_array_mut)
                    .ok_or_else(|| AgentError::ToolFailure("scene has no nodes array".into()))?;
                if nodes.len() >= 10_000 {
                    return Err(AgentError::ToolFailure("scene node limit of 10,000 reached".into()));
                }
                let nonce = SystemTime::now().duration_since(UNIX_EPOCH)
                    .map_err(|error| AgentError::ToolFailure(error.to_string()))?.as_nanos();
                let node = json!({
                    "id":format!("agent-node-{nonce}"),
                    "name":name,
                    "kind":kind,
                    "transform":{"translation":translation,"scale":scale}
                });
                nodes.push(node.clone());
                serde_json::to_string(&json!({"created":node}))
                    .map_err(|error| AgentError::ToolFailure(error.to_string()))
            }
            SceneAction::MovePrimitive => {
                let id = input.get("id").and_then(Value::as_str).unwrap_or_default();
                if id.is_empty() {
                    return Err(AgentError::ToolFailure("a node ID is required".into()));
                }
                let translation_value = input.get("translation")
                    .ok_or_else(|| AgentError::ToolFailure("translation is required".into()))?;
                let translation = vector3(Some(translation_value), "translation", [0.0; 3])?;
                let nodes = scene.get_mut("nodes").and_then(Value::as_array_mut)
                    .ok_or_else(|| AgentError::ToolFailure("scene has no nodes array".into()))?;
                let node = nodes.iter_mut().find(|node| node.get("id").and_then(Value::as_str) == Some(id))
                    .ok_or_else(|| AgentError::ToolFailure(format!("node {id} was not found")))?;
                let transform = node.get_mut("transform").and_then(Value::as_object_mut)
                    .ok_or_else(|| AgentError::ToolFailure(format!("node {id} has no transform object")))?;
                transform.insert("translation".into(), json!(translation));
                serde_json::to_string(&json!({"moved_id":id,"translation":translation}))
                    .map_err(|error| AgentError::ToolFailure(error.to_string()))
            }
        }
    }
}

fn run_agent(prompt: String, scene: Value) -> Result<Value, String> {
    if prompt.trim().is_empty() {
        return Err("Enter a task for the agent.".into());
    }
    crate::scene_validation::validate_preview_scene(&scene)?;
    let provider = OpenAiCompatibleProvider::from_environment()?;
    let scene_state = Arc::new(Mutex::new(scene));
    let mut runtime = AgentRuntime::new(
        Arc::new(provider),
        PermissionPolicy::deny_all().allow_tools([
            "scene.inspect",
            "scene.add_primitive",
            "scene.move_primitive",
        ]),
        RuntimeLimits::default(),
    ).map_err(|error| format!("Could not initialize agent runtime: {error:?}"))?;
    for action in [SceneAction::Inspect, SceneAction::AddPrimitive, SceneAction::MovePrimitive] {
        runtime.register_tool(Arc::new(SceneTool { scene: Arc::clone(&scene_state), action }))
            .map_err(|error| format!("Could not register scene tool: {error:?}"))?;
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?.as_nanos();
    let system = AgentMessage::system(
        "You are the Axiom3D scene agent. Inspect the scene before referring to node IDs.          You may only inspect, add cube/sphere/plane preview primitives, and move existing preview nodes.          Use the tools for all scene changes; never claim a change succeeded unless the tool result confirms it.          Coordinates are right-handed and Y-up in this preview. Do not claim to edit Blender unless the user explicitly asks and the Blender bridge tools are available."
    );
    let report = runtime.run(
        TaskId::new(format!("ide-agent-{nonce}")).map_err(|error| format!("Invalid task ID: {error:?}"))?,
        vec![system, AgentMessage::user(prompt)],
    ).map_err(|error| format!("Agent runtime failed: {error:?}"))?;
    let final_scene = scene_state.lock()
        .map_err(|_| "Scene lock is poisoned.")?.clone();
    crate::scene_validation::validate_preview_scene(&final_scene)?;
    Ok(json!({
        "reply":report.final_message,
        "scene":final_scene,
        "turns":report.turns,
        "tool_calls":report.tool_calls,
        "journal":report.journal
    }))
}

#[tauri::command]
pub async fn agent_chat(prompt: String, scene: Value) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || run_agent(prompt, scene))
        .await
        .map_err(|error| format!("Agent worker failed: {error}"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use axiom_agent_runtime::{AgentMessage, TaskId};
    use std::{
        io::{BufRead, Read, Write},
        net::{TcpListener, TcpStream},
        thread,
    };

    fn receive_request(stream: &mut TcpStream) -> Value {
        let mut reader = std::io::BufReader::new(stream.try_clone().unwrap());
        let mut content_length = 0usize;
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            if line == "\r\n" || line.is_empty() { break; }
            let lower = line.to_ascii_lowercase();
            if let Some(value) = lower.strip_prefix("content-length:") {
                content_length = value.trim().parse().unwrap();
            }
        }
        let mut body = vec![0u8; content_length];
        reader.read_exact(&mut body).unwrap();
        serde_json::from_slice(&body).unwrap()
    }

    fn respond(stream: &mut TcpStream, payload: Value) {
        let body = serde_json::to_vec(&payload).unwrap();
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        ).unwrap();
        stream.write_all(&body).unwrap();
        stream.flush().unwrap();
    }

    #[test]
    fn provider_rejects_oversized_response_body_before_json_parsing() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = receive_request(&mut stream);
            let body = vec![b' '; MAX_PROVIDER_RESPONSE_BYTES + 1];
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            ).unwrap();
            let _ = stream.write_all(&body);
            stream.flush().unwrap();
        });
        let provider = OpenAiCompatibleProvider {
            client: Client::builder().timeout(Duration::from_secs(10)).build().unwrap(),
            base_url: format!("http://{address}/v1"),
            api_key: "local".into(),
            model: "mock-model".into(),
        };
        let request = AgentRequest {
            task_id: TaskId("oversized-response-test".into()),
            messages: vec![AgentMessage::user("hello")],
            tools: Vec::new(),
            turn_index: 0,
        };
        let error = provider.generate(&request).unwrap_err();
        assert!(format!("{error:?}").contains("exceeds"));
        server.join().unwrap();
    }

    #[test]
    fn openai_compatible_provider_round_trips_tool_calls_and_tool_results() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = thread::spawn(move || {
            let (mut first, _) = listener.accept().unwrap();
            let first_body = receive_request(&mut first);
            assert_eq!(first_body["model"], "mock-model");
            assert_eq!(first_body["tools"][0]["function"]["name"], "scene.add_primitive");
            respond(&mut first, json!({
                "choices":[{
                    "message":{
                        "role":"assistant",
                        "content":null,
                        "tool_calls":[{
                            "id":"call-1",
                            "type":"function",
                            "function":{
                                "name":"scene.add_primitive",
                                "arguments": r#"{"name":"Block","kind":"cube"}"#
                            }
                        }]
                    },
                    "finish_reason":"tool_calls"
                }]
            }));

            let (mut second, _) = listener.accept().unwrap();
            let second_body = receive_request(&mut second);
            assert_eq!(second_body["messages"][1]["tool_calls"][0]["id"], "call-1");
            assert_eq!(second_body["messages"][2]["role"], "tool");
            assert_eq!(second_body["messages"][2]["tool_call_id"], "call-1");
            respond(&mut second, json!({
                "choices":[{"message":{"role":"assistant","content":"Added Block."},"finish_reason":"stop"}]
            }));
            (first_body, second_body)
        });

        let provider = OpenAiCompatibleProvider {
            client: Client::builder().timeout(Duration::from_secs(10)).build().unwrap(),
            base_url: format!("http://{address}/v1"),
            api_key: "local".into(),
            model: "mock-model".into(),
        };
        let descriptor = ToolDescriptor {
            name: "scene.add_primitive".into(),
            description: "Add a preview primitive.".into(),
            input_contract: r#"{"type":"object","properties":{"name":{"type":"string"},"kind":{"type":"string"}},"required":["name","kind"]}"#.into(),
            requires_confirmation: false,
        };
        let first_request = AgentRequest {
            task_id: TaskId("provider-test".into()),
            messages: vec![AgentMessage::user("Add a cube named Block.")],
            tools: vec![descriptor.clone()],
            turn_index: 0,
        };
        let first_response = provider.generate(&first_request).unwrap();
        assert_eq!(first_response.tool_calls.len(), 1);
        assert_eq!(first_response.tool_calls[0].call_id, "call-1");

        let second_request = AgentRequest {
            task_id: TaskId("provider-test".into()),
            messages: vec![
                AgentMessage::user("Add a cube named Block."),
                AgentMessage {
                    role: axiom_agent_runtime::MessageRole::Assistant,
                    content: String::new(),
                    tool_call_id: None,
                    tool_name: None,
                    tool_calls: first_response.tool_calls.clone(),
                },
                AgentMessage {
                    role: axiom_agent_runtime::MessageRole::Tool,
                    content: r#"{"created":{"id":"node-1"}}"#.into(),
                    tool_call_id: Some("call-1".into()),
                    tool_name: Some("scene.add_primitive".into()),
                    tool_calls: Vec::new(),
                },
            ],
            tools: vec![descriptor],
            turn_index: 1,
        };
        let second_response = provider.generate(&second_request).unwrap();
        assert_eq!(second_response.message, "Added Block.");
        assert!(second_response.tool_calls.is_empty());
        assert_eq!(second_response.finish_reason, FinishReason::Completed);
        let (first_body, second_body) = server.join().unwrap();
        assert_eq!(first_body["messages"][0]["content"], "Add a cube named Block.");
        assert_eq!(second_body["messages"][2]["content"], r#"{"created":{"id":"node-1"}}"#);
    }
    fn test_scene() -> Arc<Mutex<Value>> {
        Arc::new(Mutex::new(json!({
            "schema_version": 1,
            "nodes": [{
                "id": "cube-1",
                "name": "Cube",
                "kind": "cube",
                "transform": {
                    "translation": [0.0, 0.6, 0.0],
                    "scale": [1.0, 1.0, 1.0]
                }
            }]
        })))
    }

    #[test]
    fn scene_tools_add_move_and_inspect_a_single_staged_scene() {
        let scene = test_scene();
        let add = SceneTool { scene: Arc::clone(&scene), action: SceneAction::AddPrimitive };
        let created: Value = serde_json::from_str(&add.execute(
            r#"{"name":"Gear","kind":"cube","translation":[1,2,3],"scale":[2,2,2]}"#
        ).unwrap()).unwrap();
        let created_id = created["created"]["id"].as_str().unwrap().to_owned();
        assert_eq!(created["created"]["name"], "Gear");
        assert_eq!(created["created"]["transform"]["translation"], json!([1.0, 2.0, 3.0]));

        let move_tool = SceneTool { scene: Arc::clone(&scene), action: SceneAction::MovePrimitive };
        let moved: Value = serde_json::from_str(&move_tool.execute(&format!(
            r#"{{"id":"{created_id}","translation":[4,5,6]}}"#
        )).unwrap()).unwrap();
        assert_eq!(moved["moved_id"], created_id);
        assert_eq!(moved["translation"], json!([4.0, 5.0, 6.0]));

        let inspect = SceneTool { scene: Arc::clone(&scene), action: SceneAction::Inspect };
        let snapshot: Value = serde_json::from_str(&inspect.execute("{}").unwrap()).unwrap();
        assert_eq!(snapshot["nodes"].as_array().unwrap().len(), 2);
        assert_eq!(snapshot["nodes"][1]["transform"]["translation"], json!([4.0, 5.0, 6.0]));
    }

    #[test]
    fn scene_tools_reject_invalid_vectors_and_do_not_partially_mutate() {
        let scene = test_scene();
        let add = SceneTool { scene: Arc::clone(&scene), action: SceneAction::AddPrimitive };
        assert!(add.execute(r#"{"name":"Bad","kind":"cube","translation":[0,1]}"#).is_err());
        assert!(add.execute(r#"{"name":"Bad","kind":"cube","scale":[1,0,1]}"#).is_err());
        assert!(add.execute(r#"{"name":"Bad","kind":"cube","translation":[0,1,1e999]}"#).is_err());
        assert_eq!(scene.lock().unwrap()["nodes"].as_array().unwrap().len(), 1);

        let move_tool = SceneTool { scene: Arc::clone(&scene), action: SceneAction::MovePrimitive };
        assert!(move_tool.execute(r#"{"id":"cube-1","translation":[1,2]}"#).is_err());
        assert_eq!(scene.lock().unwrap()["nodes"][0]["transform"]["translation"], json!([0.0, 0.6, 0.0]));
    }

}
