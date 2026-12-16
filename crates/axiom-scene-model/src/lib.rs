//! Representation-neutral scene model, project metadata, constraints and persistence.
use serde::{Deserialize, Serialize};
use std::{collections::{BTreeMap, BTreeSet, VecDeque}, fs, fs::OpenOptions, io::Write, path::Path, time::{SystemTime, UNIX_EPOCH}};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub struct NodeId(pub String);
impl NodeId {
    pub fn new(value: impl Into<String>) -> Result<Self, SceneError> {
        let value=value.into();
        if value.trim().is_empty() { return Err(SceneError::EmptyIdentifier); }
        Ok(Self(value))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Vec3 { pub x:f64, pub y:f64, pub z:f64 }
impl Vec3 {
    pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
    pub fn is_finite(self)->bool { self.x.is_finite()&&self.y.is_finite()&&self.z.is_finite() }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Transform { pub translation:Vec3, pub rotation:[f64;4], pub scale:Vec3 }
impl Default for Transform {
    fn default()->Self { Self{translation:Vec3::ZERO,rotation:[0.0,0.0,0.0,1.0],scale:Vec3{x:1.0,y:1.0,z:1.0}} }
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum NodeKind { Scene,Object,Component,Light,Camera,Joint,Constraint,Collection,Custom(String) }
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum RelationKind { ParentOf,AttachedTo,ConnectedTo,HingedTo,DependsOn,ConstrainedBy,Custom(String) }
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Relation { pub from:NodeId,pub to:NodeId,pub kind:RelationKind }

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum RepresentationKind { Mesh,BoundaryRepresentation,Parametric,ConstructiveSolidGeometry,SignedDistanceField,PointCloud,Volume,Skeleton,ProceduralGraph,Custom(String) }
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum RepresentationValidity { Current,Stale,Invalid,Unavailable }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RepresentationRecord {
    pub id:String, pub kind:RepresentationKind, pub schema_version:u32, pub asset_uri:String,
    pub authoritative:bool, pub source_revision:u64, pub validity:RepresentationValidity,
    pub units:Option<String>, pub coordinate_frame:Option<String>, pub tolerance:Option<f64>,
    /// IDs of representations on the same node that this representation derives from.
    pub derived_from:Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ConstraintKind {
    FixedTransform, Distance{target:f64}, AngleRadians{target:f64},
    Coincident, Parallel, Perpendicular, Align{axis:[f64;3]}, Custom{type_id:String,parameters:BTreeMap<String,f64>},
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Constraint {
    pub id:String, pub kind:ConstraintKind, pub participants:Vec<NodeId>,
    pub enabled:bool, pub driving:bool, pub tolerance:f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SceneNode {
    pub id:NodeId,pub name:String,pub kind:NodeKind,pub transform:Transform,
    pub representations:BTreeMap<String,RepresentationRecord>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub schema_version:u32,pub revision:u64,pub nodes:BTreeMap<NodeId,SceneNode>,
    pub relations:Vec<Relation>,pub constraints:Vec<Constraint>,
}
impl Default for Scene {
    fn default()->Self { Self{schema_version:1,revision:0,nodes:BTreeMap::new(),relations:Vec::new(),constraints:Vec::new()} }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectManifest {
    pub format:String,pub format_version:u32,pub project_id:String,pub name:String,
    pub created_unix_ms:u128,pub scene_file:String,pub asset_directory:String,
    pub units:String,pub coordinate_system:String,
}
impl ProjectManifest {
    pub fn to_json_pretty(&self)->Result<String,PersistenceError>{
        self.validate()?;
        serde_json::to_string_pretty(self).map_err(|e|PersistenceError::Json(e.to_string()))
    }
    pub fn from_json(input:&str)->Result<Self,PersistenceError>{
        let manifest:Self=serde_json::from_str(input).map_err(|e|PersistenceError::Json(e.to_string()))?;
        manifest.validate()?; Ok(manifest)
    }
    pub fn save_json(&self,path:impl AsRef<Path>)->Result<(),PersistenceError>{
        let path=path.as_ref();let data=self.to_json_pretty()?;
        write_file_safely(path, data.as_bytes())
    }
    pub fn load_json(path:impl AsRef<Path>)->Result<Self,PersistenceError>{
        let data=fs::read_to_string(path).map_err(|e|PersistenceError::Io(e.to_string()))?;
        Self::from_json(&data)
    }
    pub fn validate(&self)->Result<(),PersistenceError>{
        if self.format!="axiom3d-project" || self.format_version!=1 || self.project_id.trim().is_empty()
            || self.name.trim().is_empty() || self.scene_file.trim().is_empty()
            || self.asset_directory.trim().is_empty() || self.units.trim().is_empty()
            || self.coordinate_system.trim().is_empty() { return Err(PersistenceError::InvalidManifest); }
        let scene=Path::new(&self.scene_file);
        let assets=Path::new(&self.asset_directory);
        if scene.is_absolute() || assets.is_absolute() || scene.components().any(|c| matches!(c,std::path::Component::ParentDir))
            || assets.components().any(|c| matches!(c,std::path::Component::ParentDir)) {
            return Err(PersistenceError::UnsafeProjectPath);
        }
        Ok(())
    }
}

fn validate_constraint(constraint:&Constraint)->Result<(),SceneError>{
    let invalid = constraint.id.trim().is_empty() || constraint.participants.is_empty()
        || !constraint.tolerance.is_finite() || constraint.tolerance < 0.0
        || match &constraint.kind {
            ConstraintKind::Distance{target} => !target.is_finite() || *target < 0.0,
            ConstraintKind::AngleRadians{target} => !target.is_finite(),
            ConstraintKind::Align{axis} => axis.iter().any(|v|!v.is_finite())
                || axis.iter().map(|v|v*v).sum::<f64>() <= f64::EPSILON,
            ConstraintKind::Custom{type_id,parameters} => type_id.trim().is_empty()
                || parameters.values().any(|v|!v.is_finite()),
            _ => false,
        };
    if invalid { Err(SceneError::InvalidConstraint(constraint.id.clone())) } else { Ok(()) }
}

fn safe_asset_reference(value:&str)->bool {
    let normalized=value.replace('\\', "/");
    let path=Path::new(&normalized);
    !normalized.trim().is_empty() && !path.is_absolute() && !normalized.starts_with('/')
        && !normalized.as_bytes().get(1).is_some_and(|b| *b==b':')
        && !path.components().any(|part|matches!(part,std::path::Component::ParentDir))
}

#[derive(Clone,Debug,Eq,PartialEq)]
pub enum PersistenceError { InvalidManifest,UnsafeProjectPath,Io(String),Json(String) }

/// Writes through a unique same-directory staging file and preserves the previous
/// destination if replacement fails. On Unix, rename is atomic. Windows uses a
/// backup-and-restore replacement because std::fs::rename cannot overwrite a file.
pub fn write_file_safely(path: impl AsRef<Path>, bytes: &[u8]) -> Result<(), PersistenceError> {
    let target = path.as_ref();
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let file_name = target.file_name().and_then(|name| name.to_str())
        .ok_or_else(|| PersistenceError::Io("target filename is not valid UTF-8".into()))?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)
        .map_err(|error| PersistenceError::Io(error.to_string()))?.as_nanos();
    let temporary = parent.join(format!(".{file_name}.{}.{}.tmp", std::process::id(), nonce));
    let mut staged = OpenOptions::new().write(true).create_new(true).open(&temporary)
        .map_err(|error| PersistenceError::Io(format!("could not create staging file: {error}")))?;
    let write_result = staged.write_all(bytes).and_then(|_| staged.sync_all());
    drop(staged);
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temporary);
        return Err(PersistenceError::Io(format!("could not flush staging file: {error}")));
    }

    #[cfg(not(windows))]
    let replace_result = fs::rename(&temporary, target);

    #[cfg(windows)]
    let replace_result = {
        if target.exists() {
            let backup = parent.join(format!(".{file_name}.{}.{}.bak", std::process::id(), nonce));
            match fs::rename(target, &backup) {
                Err(error) => Err(error),
                Ok(()) => match fs::rename(&temporary, target) {
                    Ok(()) => {
                        let _ = fs::remove_file(backup);
                        Ok(())
                    }
                    Err(error) => match fs::rename(&backup, target) {
                        Ok(()) => Err(error),
                        Err(restore_error) => Err(std::io::Error::new(
                            error.kind(),
                            format!("replacement failed ({error}); restore failed ({restore_error})"),
                        )),
                    },
                },
            }
        } else {
            fs::rename(&temporary, target)
        }
    };

    if let Err(error) = replace_result {
        let _ = fs::remove_file(&temporary);
        return Err(PersistenceError::Io(format!("could not replace destination: {error}")));
    }
    Ok(())
}

#[derive(Clone,Debug,Eq,PartialEq)]
pub enum SceneError {
    EmptyIdentifier,DuplicateNode(NodeId),MissingNode(NodeId),SelfRelation(NodeId),DuplicateRelation,
    InvalidTransform(NodeId),InvalidRepresentation(String),MultipleAuthoritativeRepresentations(NodeId),
    InvalidConstraint(String),DuplicateConstraint(String),MissingDependency{node:NodeId,representation:String},
    DependencyCycle{node:NodeId,representation:String},
}

impl Scene {
    pub fn insert_node(&mut self,node:SceneNode)->Result<(),SceneError>{
        if self.nodes.contains_key(&node.id){return Err(SceneError::DuplicateNode(node.id));}
        self.nodes.insert(node.id.clone(),node);Ok(())
    }
    pub fn add_relation(&mut self,relation:Relation)->Result<(),SceneError>{
        if relation.from==relation.to{return Err(SceneError::SelfRelation(relation.from));}
        if !self.nodes.contains_key(&relation.from){return Err(SceneError::MissingNode(relation.from));}
        if !self.nodes.contains_key(&relation.to){return Err(SceneError::MissingNode(relation.to));}
        if self.relations.contains(&relation){return Err(SceneError::DuplicateRelation);}
        self.relations.push(relation);Ok(())
    }
    pub fn add_constraint(&mut self,constraint:Constraint)->Result<(),SceneError>{
        if constraint.id.trim().is_empty() || self.constraints.iter().any(|c|c.id==constraint.id) {
            return Err(SceneError::DuplicateConstraint(constraint.id));
        }
        validate_constraint(&constraint)?;
        for id in &constraint.participants { if !self.nodes.contains_key(id){return Err(SceneError::MissingNode(id.clone()));} }
        self.constraints.push(constraint);Ok(())
    }
    pub fn validate(&self)->Result<(),SceneError>{
        for (key,node) in &self.nodes {
            if key != &node.id || node.id.0.trim().is_empty() {
                return Err(SceneError::EmptyIdentifier);
            }
            let t=node.transform; let norm:f64=t.rotation.iter().map(|v|v*v).sum();
            if !t.translation.is_finite()||!t.scale.is_finite()||t.rotation.iter().any(|v|!v.is_finite())||!norm.is_finite()||norm<=f64::EPSILON {
                return Err(SceneError::InvalidTransform(node.id.clone()));
            }
            let authoritative:BTreeSet<_>=node.representations.values().filter(|r|r.authoritative&&r.validity==RepresentationValidity::Current).map(|r|&r.id).collect();
            if authoritative.len()>1{return Err(SceneError::MultipleAuthoritativeRepresentations(node.id.clone()));}
            for (key,r) in &node.representations {
                if key!=&r.id||r.id.trim().is_empty()||r.schema_version==0||r.asset_uri.trim().is_empty()||!safe_asset_reference(&r.asset_uri)||r.tolerance.is_some_and(|v|!v.is_finite()||v<0.0) {
                    return Err(SceneError::InvalidRepresentation(key.clone()));
                }
            }
        }
        let mut relation_set:Vec<&Relation>=Vec::new();
        for r in &self.relations {
            if r.from == r.to { return Err(SceneError::SelfRelation(r.from.clone())); }
            if relation_set.contains(&r) { return Err(SceneError::DuplicateRelation); }
            relation_set.push(r);
            if !self.nodes.contains_key(&r.from){return Err(SceneError::MissingNode(r.from.clone()));}
            if !self.nodes.contains_key(&r.to){return Err(SceneError::MissingNode(r.to.clone()));}
        }
        let mut ids=BTreeSet::new();
        for constraint in &self.constraints {
            if !ids.insert(&constraint.id){return Err(SceneError::DuplicateConstraint(constraint.id.clone()));}
            validate_constraint(constraint)?;
            for id in &constraint.participants {if !self.nodes.contains_key(id){return Err(SceneError::MissingNode(id.clone()));}}
        }
        self.validate_representation_dependencies()
    }
    pub fn validate_representation_dependencies(&self)->Result<(),SceneError>{
        for node in self.nodes.values(){
            let reps=&node.representations;
            let mut marks:BTreeMap<&str,u8>=BTreeMap::new();
            fn visit<'a>(id:&'a str,reps:&'a BTreeMap<String,RepresentationRecord>,marks:&mut BTreeMap<&'a str,u8>,node:&NodeId)->Result<(),SceneError>{
                match marks.get(id).copied(){Some(1)=>return Err(SceneError::DependencyCycle{node:node.clone(),representation:id.into()}),Some(2)=>return Ok(()),_=>{}}
                let rep=reps.get(id).ok_or_else(||SceneError::MissingDependency{node:node.clone(),representation:id.into()})?;
                marks.insert(id,1);
                for dep in &rep.derived_from {visit(dep,reps,marks,node)?;}
                marks.insert(id,2);Ok(())
            }
            for id in reps.keys(){visit(id,reps,&mut marks,&node.id)?;}
        }
        Ok(())
    }
    /// Marks all transitive dependents of a changed representation stale.
    pub fn invalidate_dependents(&mut self,node_id:&NodeId,changed:&str)->Result<Vec<String>,SceneError>{
        let node=self.nodes.get_mut(node_id).ok_or_else(||SceneError::MissingNode(node_id.clone()))?;
        if !node.representations.contains_key(changed){return Err(SceneError::MissingDependency{node:node_id.clone(),representation:changed.into()});}
        let mut queue=VecDeque::from([changed.to_owned()]);
        let mut seen=BTreeSet::new(); let mut invalidated=Vec::new();
        while let Some(current)=queue.pop_front(){
            if !seen.insert(current.clone()){continue;}
            for rep in node.representations.values_mut(){
                if rep.derived_from.contains(&current) {
                    if rep.validity==RepresentationValidity::Current {
                        rep.validity=RepresentationValidity::Stale;
                        invalidated.push(rep.id.clone());
                    }
                    queue.push_back(rep.id.clone());
                }
            }
        }
        Ok(invalidated)
    }
    pub fn to_json_pretty(&self)->Result<String,PersistenceError>{
        self.validate().map_err(|e|PersistenceError::Json(format!("invalid scene: {e:?}")))?;
        serde_json::to_string_pretty(self).map_err(|e|PersistenceError::Json(e.to_string()))
    }
    pub fn from_json(input:&str)->Result<Self,PersistenceError>{
        let scene:Self=serde_json::from_str(input).map_err(|e|PersistenceError::Json(e.to_string()))?;
        scene.validate().map_err(|e|PersistenceError::Json(format!("invalid scene: {e:?}")))?;
        Ok(scene)
    }
    pub fn save_json(&self,path:impl AsRef<Path>)->Result<(),PersistenceError>{
        let path=path.as_ref();let data=self.to_json_pretty()?;
        write_file_safely(path, data.as_bytes())
    }
    pub fn load_json(path:impl AsRef<Path>)->Result<Self,PersistenceError>{
        let data=fs::read_to_string(path).map_err(|e|PersistenceError::Io(e.to_string()))?;
        Self::from_json(&data)
    }
}


#[cfg(test)]
mod phase1_tests {
    use super::*;
    fn node(id:&str)->SceneNode {
        SceneNode{id:NodeId::new(id).unwrap(),name:id.into(),kind:NodeKind::Object,
            transform:Transform::default(),representations:BTreeMap::new()}
    }
    fn rep(id:&str,deps:Vec<&str>)->RepresentationRecord {
        RepresentationRecord{id:id.into(),kind:RepresentationKind::Mesh,schema_version:1,
            asset_uri:format!("assets/{id}.mesh"),authoritative:false,source_revision:0,
            validity:RepresentationValidity::Current,units:Some("m".into()),
            coordinate_frame:Some("world".into()),tolerance:Some(1e-6),
            derived_from:deps.into_iter().map(str::to_owned).collect()}
    }
    #[test]
    fn scene_json_round_trip_preserves_semantics() {
        let mut scene=Scene::default();
        let mut n=node("wall");n.representations.insert("source".into(),rep("source",vec![]));
        scene.insert_node(n).unwrap();
        let encoded=scene.to_json_pretty().unwrap();
        assert_eq!(Scene::from_json(&encoded).unwrap(),scene);
    }
    #[test]
    fn invalidates_transitive_representation_dependents() {
        let mut scene=Scene::default();let mut n=node("wall");
        n.representations.insert("a".into(),rep("a",vec![]));
        n.representations.insert("b".into(),rep("b",vec!["a"]));
        n.representations.insert("c".into(),rep("c",vec!["b"]));
        scene.insert_node(n).unwrap();
        let invalidated=scene.invalidate_dependents(&NodeId("wall".into()),"a").unwrap();
        assert_eq!(invalidated.len(),2);
        assert_eq!(scene.nodes[&NodeId("wall".into())].representations["b"].validity,RepresentationValidity::Stale);
        assert_eq!(scene.nodes[&NodeId("wall".into())].representations["c"].validity,RepresentationValidity::Stale);
    }
    #[test]
    fn rejects_missing_representation_dependency() {
        let mut scene=Scene::default();let mut n=node("wall");
        n.representations.insert("b".into(),rep("b",vec!["missing"]));
        scene.insert_node(n).unwrap();
        assert!(matches!(scene.validate(),Err(SceneError::MissingDependency{..})));
    }
    #[test]
    fn rejects_representation_dependency_cycle() {
        let mut scene=Scene::default();let mut n=node("wall");
        n.representations.insert("a".into(),rep("a",vec!["b"]));
        n.representations.insert("b".into(),rep("b",vec!["a"]));
        scene.insert_node(n).unwrap();
        assert!(matches!(scene.validate(),Err(SceneError::DependencyCycle{..})));
    }
    #[test]
    fn stores_typed_constraints_and_checks_participants() {
        let mut scene=Scene::default();scene.insert_node(node("a")).unwrap();scene.insert_node(node("b")).unwrap();
        scene.add_constraint(Constraint{id:"distance-1".into(),kind:ConstraintKind::Distance{target:2.0},
            participants:vec![NodeId("a".into()),NodeId("b".into())],enabled:true,driving:true,tolerance:1e-5}).unwrap();
        assert!(scene.validate().is_ok());
    }
    #[test]
    fn rejects_parent_traversal_in_project_manifest() {
        let manifest=ProjectManifest{format:"axiom3d-project".into(),format_version:1,project_id:"p1".into(),
            name:"test".into(),created_unix_ms:0,scene_file:"../outside.json".into(),
            asset_directory:"assets".into(),units:"m".into(),coordinate_system:"right-handed-z-up".into()};
        assert_eq!(manifest.validate(),Err(PersistenceError::UnsafeProjectPath));
    }
}

#[cfg(test)]
mod manifest_tests {
    use super::*;
    #[test]
    fn project_manifest_round_trip() {
        let m=ProjectManifest{format:"axiom3d-project".into(),format_version:1,project_id:"id-1".into(),
            name:"Demo".into(),created_unix_ms:42,scene_file:"scene/main.json".into(),
            asset_directory:"assets".into(),units:"m".into(),coordinate_system:"right-handed-z-up".into()};
        assert_eq!(ProjectManifest::from_json(&m.to_json_pretty().unwrap()).unwrap(),m);
    }
}

#[cfg(test)]
mod asset_reference_tests {
    use super::*;
    #[test]
    fn rejects_asset_path_traversal() {
        let mut scene=Scene::default();
        let mut n=SceneNode{id:NodeId("asset".into()),name:"asset".into(),kind:NodeKind::Object,
            transform:Transform::default(),representations:BTreeMap::new()};
        n.representations.insert("mesh".into(),RepresentationRecord{id:"mesh".into(),
            kind:RepresentationKind::Mesh,schema_version:1,asset_uri:"../../secret.mesh".into(),
            authoritative:true,source_revision:0,validity:RepresentationValidity::Current,
            units:None,coordinate_frame:None,tolerance:None,derived_from:vec![]});
        scene.insert_node(n).unwrap();
        assert!(matches!(scene.validate(),Err(SceneError::InvalidRepresentation(_))));
    }
}

#[cfg(test)]
mod stale_chain_tests {
    use super::*;
    #[test]
    fn invalidation_propagates_through_already_stale_intermediate() {
        let mut scene=Scene::default();
        let mut node=SceneNode{id:NodeId("n".into()),name:"n".into(),kind:NodeKind::Object,
            transform:Transform::default(),representations:BTreeMap::new()};
        let make=|id:&str,deps:Vec<&str>,validity|RepresentationRecord{id:id.into(),
            kind:RepresentationKind::Mesh,schema_version:1,asset_uri:format!("assets/{id}"),
            authoritative:false,source_revision:0,validity,units:None,coordinate_frame:None,
            tolerance:None,derived_from:deps.into_iter().map(str::to_owned).collect()};
        node.representations.insert("a".into(),make("a",vec![],RepresentationValidity::Current));
        node.representations.insert("b".into(),make("b",vec!["a"],RepresentationValidity::Stale));
        node.representations.insert("c".into(),make("c",vec!["b"],RepresentationValidity::Current));
        scene.insert_node(node).unwrap();
        let changed=scene.invalidate_dependents(&NodeId("n".into()),"a").unwrap();
        assert_eq!(changed,vec!["c".to_owned()]);
        assert_eq!(scene.nodes[&NodeId("n".into())].representations["c"].validity,RepresentationValidity::Stale);
    }
}


#[cfg(test)]
mod safe_write_tests {
    use super::{write_file_safely, ProjectManifest, Scene};
    use std::{fs, time::{SystemTime, UNIX_EPOCH}};

    #[test]
    fn safely_creates_and_replaces_existing_json_file() {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let directory = std::env::temp_dir().join(format!("axiom-scene-safe-write-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let target = directory.join("scene.json");

        write_file_safely(&target, br#"{"revision":1}"#).unwrap();
        write_file_safely(&target, br#"{"revision":2}"#).unwrap();
        assert_eq!(fs::read(&target).unwrap(), br#"{"revision":2}"#);
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn scene_and_manifest_save_json_replace_existing_files() {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let directory = std::env::temp_dir().join(format!("axiom-scene-save-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();

        let scene_path = directory.join("scene.json");
        let mut scene = Scene::default();
        scene.revision = 1;
        scene.save_json(&scene_path).unwrap();
        scene.revision = 2;
        scene.save_json(&scene_path).unwrap();
        assert_eq!(Scene::load_json(&scene_path).unwrap().revision, 2);

        let manifest_path = directory.join("project.json");
        let mut manifest = ProjectManifest {
            format: "axiom3d-project".into(),
            format_version: 1,
            project_id: "safe-save-test".into(),
            name: "First".into(),
            created_unix_ms: 1,
            scene_file: "scene.json".into(),
            asset_directory: "assets".into(),
            units: "m".into(),
            coordinate_system: "right-handed-z-up".into(),
        };
        manifest.save_json(&manifest_path).unwrap();
        manifest.name = "Second".into();
        manifest.save_json(&manifest_path).unwrap();
        assert_eq!(ProjectManifest::load_json(&manifest_path).unwrap().name, "Second");

        fs::remove_dir_all(directory).unwrap();
    }
}
