//! Host-side JSONL protocol contract for the Blender bridge.
//! Process spawning, timeouts and sandboxing belong to the trusted desktop host.
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const PROTOCOL_VERSION: u32 = 1;
pub const MAX_LINE_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlenderOperation {
    Capabilities,
    #[serde(rename = "scene.snapshot")]
    SceneSnapshot,
    #[serde(rename = "object.create_mesh")]
    CreateMesh,
    #[serde(rename = "object.set_transform")]
    SetTransform,
    #[serde(rename = "render.capture")]
    RenderCapture,
    #[serde(rename = "project.save")]
    ProjectSave,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BridgeRequest {
    pub protocol: u32,
    pub request_id: String,
    pub operation: BlenderOperation,
    #[serde(default)]
    pub args: Value,
}
impl BridgeRequest {
    pub fn new(request_id: impl Into<String>, operation: BlenderOperation, args: Value) -> Result<Self, ProtocolError> {
        let request = Self { protocol: PROTOCOL_VERSION, request_id: request_id.into(), operation, args };
        request.validate()?;
        Ok(request)
    }
    pub fn validate(&self) -> Result<(), ProtocolError> {
        if self.protocol != PROTOCOL_VERSION { return Err(ProtocolError::ProtocolMismatch(self.protocol)); }
        if self.request_id.is_empty() || self.request_id.len() > 128 { return Err(ProtocolError::InvalidRequestId); }
        if !self.args.is_object() { return Err(ProtocolError::InvalidArguments); }
        Ok(())
    }
    pub fn encode_line(&self) -> Result<Vec<u8>, ProtocolError> {
        self.validate()?;
        let mut bytes = serde_json::to_vec(self).map_err(|e| ProtocolError::Json(e.to_string()))?;
        if bytes.len() > MAX_LINE_BYTES { return Err(ProtocolError::RequestTooLarge(bytes.len())); }
        bytes.push(b'\n');
        Ok(bytes)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BridgeError {
    pub code: String,
    pub message: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BridgeResponse {
    pub protocol: u32,
    pub request_id: Option<String>,
    pub ok: bool,
    #[serde(default)]
    pub result: Option<Value>,
    #[serde(default)]
    pub error: Option<BridgeError>,
}
impl BridgeResponse {
    pub fn decode_line(line: &[u8], expected_id: &str) -> Result<Self, ProtocolError> {
        if line.len() > MAX_LINE_BYTES { return Err(ProtocolError::ResponseTooLarge(line.len())); }
        let response: Self = serde_json::from_slice(line).map_err(|e| ProtocolError::Json(e.to_string()))?;
        if response.protocol != PROTOCOL_VERSION { return Err(ProtocolError::ProtocolMismatch(response.protocol)); }
        if response.request_id.as_deref() != Some(expected_id) { return Err(ProtocolError::RequestIdMismatch); }
        if response.ok && response.error.is_some() { return Err(ProtocolError::InvalidResponse); }
        if !response.ok && response.error.is_none() { return Err(ProtocolError::InvalidResponse); }
        Ok(response)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProtocolError {
    ProtocolMismatch(u32), InvalidRequestId, InvalidArguments, RequestTooLarge(usize),
    ResponseTooLarge(usize), RequestIdMismatch, InvalidResponse, Json(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn request_round_trips_as_jsonl() {
        let request = BridgeRequest::new("req-1", BlenderOperation::CreateMesh,
            json!({"name":"triangle","vertices":[[0,0,0],[1,0,0],[0,1,0]],"faces":[[0,1,2]]})).unwrap();
        let encoded = request.encode_line().unwrap();
        assert_eq!(encoded.last(), Some(&b'\n'));
        let decoded: BridgeRequest = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(decoded, request);
    }
    #[test]
    fn rejects_empty_and_oversized_request_ids() {
        assert_eq!(BridgeRequest::new("", BlenderOperation::Capabilities, json!({})).unwrap_err(), ProtocolError::InvalidRequestId);
        assert_eq!(BridgeRequest::new("x".repeat(129), BlenderOperation::Capabilities, json!({})).unwrap_err(), ProtocolError::InvalidRequestId);
    }
    #[test]
    fn rejects_non_object_arguments() {
        assert_eq!(BridgeRequest::new("id", BlenderOperation::Capabilities, json!([])).unwrap_err(), ProtocolError::InvalidArguments);
    }
    #[test]
    fn response_must_match_request_id() {
        let data = br#"{"protocol":1,"request_id":"other","ok":true,"result":{}}"#;
        assert_eq!(BridgeResponse::decode_line(data, "expected").unwrap_err(), ProtocolError::RequestIdMismatch);
    }
    #[test]
    fn accepts_structured_operation_error() {
        let data = br#"{"protocol":1,"request_id":"id","ok":false,"error":{"code":"not_found","message":"missing"}}"#;
        let response = BridgeResponse::decode_line(data, "id").unwrap();
        assert!(!response.ok);
        assert_eq!(response.error.unwrap().code, "not_found");
    }
    #[test]
    fn rejects_inconsistent_response() {
        let data = br#"{"protocol":1,"request_id":"id","ok":true,"error":{"code":"x","message":"y"}}"#;
        assert_eq!(BridgeResponse::decode_line(data, "id").unwrap_err(), ProtocolError::InvalidResponse);
    }
    #[test]
    fn rejects_wrong_protocol() {
        let data = br#"{"protocol":2,"request_id":"id","ok":true,"result":{}}"#;
        assert_eq!(BridgeResponse::decode_line(data, "id").unwrap_err(), ProtocolError::ProtocolMismatch(2));
    }
}
