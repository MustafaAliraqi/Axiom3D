//! Representation-neutral scene identity and relationship model.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct NodeId(pub String);
impl NodeId {
    pub fn new(value: impl Into<String>) -> Result<Self, SceneError> {
        let value = value.into();
        if value.trim().is_empty() { return Err(SceneError::EmptyIdentifier); }
        Ok(Self(value))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }
impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub translation: Vec3, pub rotation: [f64; 4], pub scale: Vec3 }
impl Default for Transform {
    fn default() -> Self {
        Self { translation: Vec3::ZERO, rotation: [0.0, 0.0, 0.0, 1.0],
            scale: Vec3 { x: 1.0, y: 1.0, z: 1.0 } }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NodeKind { Scene, Object, Component, Light, Camera, Joint, Constraint, Collection, Custom(String) }
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RelationKind { ParentOf, AttachedTo, ConnectedTo, HingedTo, DependsOn, ConstrainedBy, Custom(String) }
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Relation { pub from: NodeId, pub to: NodeId, pub kind: RelationKind }

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RepresentationKind {
    Mesh, BoundaryRepresentation, Parametric, ConstructiveSolidGeometry,
    SignedDistanceField, PointCloud, Volume, Skeleton, ProceduralGraph, Custom(String),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RepresentationValidity { Current, Stale, Invalid, Unavailable }

#[derive(Clone, Debug, PartialEq)]
pub struct RepresentationRecord {
    pub id: String,
    pub kind: RepresentationKind,
    pub schema_version: u32,
    pub asset_uri: String,
    pub authoritative: bool,
    pub source_revision: u64,
    pub validity: RepresentationValidity,
    pub units: Option<String>,
    pub coordinate_frame: Option<String>,
    pub tolerance: Option<f64>,
    pub derived_from: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SceneNode {
    pub id: NodeId, pub name: String, pub kind: NodeKind, pub transform: Transform,
    pub representations: BTreeMap<String, RepresentationRecord>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub schema_version: u32, pub revision: u64,
    pub nodes: BTreeMap<NodeId, SceneNode>, pub relations: Vec<Relation>,
}
impl Default for Scene {
    fn default() -> Self {
        Self { schema_version: 1, revision: 0, nodes: BTreeMap::new(), relations: Vec::new() }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SceneError {
    EmptyIdentifier, DuplicateNode(NodeId), MissingNode(NodeId), SelfRelation(NodeId),
    DuplicateRelation, InvalidTransform(NodeId), InvalidRepresentation(String),
    MultipleAuthoritativeRepresentations(NodeId),
}

impl Scene {
    pub fn insert_node(&mut self, node: SceneNode) -> Result<(), SceneError> {
        if self.nodes.contains_key(&node.id) { return Err(SceneError::DuplicateNode(node.id)); }
        self.nodes.insert(node.id.clone(), node);
        Ok(())
    }
    pub fn add_relation(&mut self, relation: Relation) -> Result<(), SceneError> {
        if relation.from == relation.to { return Err(SceneError::SelfRelation(relation.from)); }
        if !self.nodes.contains_key(&relation.from) { return Err(SceneError::MissingNode(relation.from)); }
        if !self.nodes.contains_key(&relation.to) { return Err(SceneError::MissingNode(relation.to)); }
        if self.relations.contains(&relation) { return Err(SceneError::DuplicateRelation); }
        self.relations.push(relation);
        Ok(())
    }
    pub fn validate(&self) -> Result<(), SceneError> {
        for node in self.nodes.values() {
            let t = node.transform;
            let rotation_finite = t.rotation.iter().all(|v| v.is_finite());
            let norm_sq: f64 = t.rotation.iter().map(|v| v * v).sum();
            if !t.translation.is_finite() || !t.scale.is_finite() || !rotation_finite
                || !norm_sq.is_finite() || norm_sq <= f64::EPSILON {
                return Err(SceneError::InvalidTransform(node.id.clone()));
            }
            let authoritative: BTreeSet<_> = node.representations.values()
                .filter(|r| r.authoritative && r.validity == RepresentationValidity::Current)
                .map(|r| &r.id).collect();
            if authoritative.len() > 1 {
                return Err(SceneError::MultipleAuthoritativeRepresentations(node.id.clone()));
            }
            for (key, record) in &node.representations {
                if key != &record.id || record.id.trim().is_empty() || record.schema_version == 0
                    || record.tolerance.is_some_and(|v| !v.is_finite() || v < 0.0) {
                    return Err(SceneError::InvalidRepresentation(key.clone()));
                }
            }
        }
        for relation in &self.relations {
            if !self.nodes.contains_key(&relation.from) { return Err(SceneError::MissingNode(relation.from.clone())); }
            if !self.nodes.contains_key(&relation.to) { return Err(SceneError::MissingNode(relation.to.clone())); }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(id: &str) -> SceneNode {
        SceneNode { id: NodeId::new(id).unwrap(), name: id.into(), kind: NodeKind::Object,
            transform: Transform::default(), representations: BTreeMap::new() }
    }
    #[test]
    fn inserts_and_validates_node() {
        let mut scene = Scene::default(); scene.insert_node(node("door")).unwrap();
        assert!(scene.validate().is_ok());
    }
    #[test]
    fn rejects_duplicate_ids() {
        let mut scene = Scene::default(); scene.insert_node(node("door")).unwrap();
        assert_eq!(scene.insert_node(node("door")).unwrap_err(), SceneError::DuplicateNode(NodeId("door".into())));
    }
    #[test]
    fn rejects_non_finite_transform() {
        let mut scene = Scene::default(); let mut invalid = node("wall");
        invalid.transform.translation.x = f64::NAN; scene.insert_node(invalid).unwrap();
        assert_eq!(scene.validate(), Err(SceneError::InvalidTransform(NodeId("wall".into()))));
    }
}
