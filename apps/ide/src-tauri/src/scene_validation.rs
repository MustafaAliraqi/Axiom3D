use axiom_scene_model::{NodeId, NodeKind, Scene, SceneNode, Transform, Vec3};
use serde_json::{json, Value};
use std::collections::BTreeMap;

const MAX_PREVIEW_NODES: usize = 10_000;
const MAX_NODE_ID_BYTES: usize = 256;
const MAX_NODE_NAME_BYTES: usize = 256;

fn vec3(value: &Value, field: &str) -> Result<Vec3, String> {
    let values = value.as_array().ok_or_else(|| format!("{field} must be a 3-number array"))?;
    if values.len() != 3 {
        return Err(format!("{field} must contain exactly three numbers"));
    }
    let number = |index: usize| -> Result<f64, String> {
        let value = values[index].as_f64().ok_or_else(|| format!("{field}[{index}] must be numeric"))?;
        if !value.is_finite() {
            return Err(format!("{field}[{index}] must be finite"));
        }
        Ok(value)
    };
    Ok(Vec3 { x: number(0)?, y: number(1)?, z: number(2)? })
}

pub fn build_preview_scene(value: &Value) -> Result<Scene, String> {
    if !value.is_object() {
        return Err("preview scene must be a JSON object".into());
    }
    let schema_version = match value.get("schema_version") {
        Some(version) => version.as_u64()
            .ok_or_else(|| "schema_version must be an unsigned integer".to_owned())?,
        None => 1,
    };
    if schema_version != 1 {
        return Err(format!("unsupported preview scene schema version: {schema_version}"));
    }
    let revision = match value.get("revision") {
        Some(revision) => revision.as_u64()
            .ok_or_else(|| "revision must be an unsigned integer".to_owned())?,
        None => 0,
    };
    let nodes = value.get("nodes").and_then(Value::as_array)
        .ok_or_else(|| "preview scene must contain a nodes array".to_owned())?;
    if nodes.len() > MAX_PREVIEW_NODES {
        return Err(format!("preview scene exceeds the {MAX_PREVIEW_NODES} node limit"));
    }
    let mut model = Scene {
        schema_version: schema_version as u32,
        revision,
        ..Scene::default()
    };

    for (index, node) in nodes.iter().enumerate() {
        let id = node.get("id").and_then(Value::as_str)
            .ok_or_else(|| format!("nodes[{index}].id must be a string"))?;
        if id.trim().is_empty() || id.len() > MAX_NODE_ID_BYTES || id.chars().any(char::is_control) {
            return Err(format!("nodes[{index}].id must contain 1..{MAX_NODE_ID_BYTES} non-control bytes"));
        }
        let name = node.get("name").and_then(Value::as_str)
            .ok_or_else(|| format!("nodes[{index}].name must be a string"))?;
        if name.trim().is_empty() || name.len() > MAX_NODE_NAME_BYTES || name.chars().any(char::is_control) {
            return Err(format!("nodes[{index}].name must contain 1..{MAX_NODE_NAME_BYTES} non-control bytes"));
        }
        let kind = node.get("kind").and_then(Value::as_str).unwrap_or_default();
        if !matches!(kind, "cube" | "sphere" | "plane") {
            return Err(format!("nodes[{index}].kind is not a supported preview primitive"));
        }
        let transform = node.get("transform")
            .ok_or_else(|| format!("nodes[{index}].transform is missing"))?;
        let translation = vec3(
            transform.get("translation").ok_or_else(|| format!("nodes[{index}].translation is missing"))?,
            &format!("nodes[{index}].translation"),
        )?;
        let scale = vec3(
            transform.get("scale").ok_or_else(|| format!("nodes[{index}].scale is missing"))?,
            &format!("nodes[{index}].scale"),
        )?;
        if [scale.x, scale.y, scale.z].iter().any(|component| component.abs() < 1e-9) {
            return Err(format!("nodes[{index}].scale components must be non-zero"));
        }
        let rotation = match transform.get("rotation") {
            Some(value) => {
                let values = value.as_array().ok_or_else(|| format!("nodes[{index}].rotation must be a 4-number quaternion"))?;
                if values.len() != 4 {
                    return Err(format!("nodes[{index}].rotation must contain exactly four numbers"));
                }
                let mut result = [0.0; 4];
                for (axis, component) in values.iter().enumerate() {
                    result[axis] = component.as_f64().ok_or_else(|| format!("nodes[{index}].rotation[{axis}] must be numeric"))?;
                    if !result[axis].is_finite() {
                        return Err(format!("nodes[{index}].rotation[{axis}] must be finite"));
                    }
                }
                result
            }
            None => [0.0, 0.0, 0.0, 1.0],
        };
        let scene_node = SceneNode {
            id: NodeId::new(id.to_owned()).map_err(|error| format!("nodes[{index}].id: {error:?}"))?,
            name: name.to_owned(),
            kind: NodeKind::Object,
            transform: Transform { translation, rotation, scale },
            representations: BTreeMap::new(),
        };
        model.insert_node(scene_node).map_err(|error| format!("nodes[{index}]: {error:?}"))?;
    }
    model.validate().map_err(|error| format!("scene model validation failed: {error:?}"))?;
    Ok(model)
}

pub fn validate_preview_scene(value: &Value) -> Result<Value, String> {
    let model = build_preview_scene(value)?;
    Ok(json!({
        "valid":true,
        "schema_version":model.schema_version,
        "revision":model.revision,
        "node_count":model.nodes.len(),
        "validated_by":"axiom-scene-model",
        "coordinate_convention":"right-handed Y-up preview; Blender bridge maps to Z-up"
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(nodes: Value) -> Value {
        json!({"schema_version":1,"revision":7,"nodes":nodes})
    }

    fn node(id: &str) -> Value {
        json!({
            "id":id,
            "name":"Cube",
            "kind":"cube",
            "transform":{"translation":[0.0,0.6,0.0],"scale":[1.0,1.0,1.0]}
        })
    }

    #[test]
    fn validates_preview_scene_through_core_scene_model() {
        let report = validate_preview_scene(&scene(json!([node("cube-1")]))).unwrap();
        assert_eq!(report["valid"], true);
        assert_eq!(report["node_count"], 1);
        assert_eq!(report["revision"], 7);
        assert_eq!(report["validated_by"], "axiom-scene-model");
    }

    #[test]
    fn rejects_duplicate_node_ids() {
        let error = validate_preview_scene(&scene(json!([node("same"), node("same")]))).unwrap_err();
        assert!(error.contains("DuplicateNode"));
    }

    #[test]
    fn rejects_zero_scale_and_invalid_quaternion() {
        let mut zero_scale = node("cube-1");
        zero_scale["transform"]["scale"] = json!([1.0,0.0,1.0]);
        assert!(validate_preview_scene(&scene(json!([zero_scale]))).unwrap_err().contains("non-zero"));

        let mut zero_rotation = node("cube-2");
        zero_rotation["transform"]["rotation"] = json!([0.0,0.0,0.0,0.0]);
        assert!(validate_preview_scene(&scene(json!([zero_rotation]))).unwrap_err().contains("InvalidTransform"));
    }
    #[test]
    fn rejects_malformed_version_metadata_and_unbounded_preview_scenes() {
        let mut wrong_version_type = scene(json!([node("cube-1")]));
        wrong_version_type["schema_version"] = json!("1");
        assert!(validate_preview_scene(&wrong_version_type).unwrap_err().contains("schema_version"));

        let mut wrong_revision_type = scene(json!([node("cube-1")]));
        wrong_revision_type["revision"] = json!(-1);
        assert!(validate_preview_scene(&wrong_revision_type).unwrap_err().contains("revision"));

        let too_many_nodes = Value::Array((0..=MAX_PREVIEW_NODES)
            .map(|index| node(&format!("node-{index}"))).collect());
        assert!(validate_preview_scene(&scene(too_many_nodes)).unwrap_err().contains("node limit"));

        let mut long_name = node("cube-1");
        long_name["name"] = Value::String("x".repeat(MAX_NODE_NAME_BYTES + 1));
        assert!(validate_preview_scene(&scene(json!([long_name]))).unwrap_err().contains("name"));
    }


}
