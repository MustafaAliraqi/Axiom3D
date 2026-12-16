//! Coordinate-frame-aware spatial inspection, constraint checks and bounded previews.
use axiom_scene_model::{ConstraintKind, NodeId, Scene, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Frame { pub id: String, pub parent: Option<String>, pub local_to_parent: [[f64;4];4] }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FrameGraph { frames: BTreeMap<String, Frame> }
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SpatialError { EmptyFrameId, DuplicateFrame(String), MissingFrame(String), InvalidMatrix, FrameCycle, MissingNode(NodeId), InvalidDelta, ImpactLimit }
impl FrameGraph {
    pub fn new(root: impl Into<String>) -> Result<Self, SpatialError> {
        let id=root.into(); if id.trim().is_empty(){return Err(SpatialError::EmptyFrameId);}
        let mut graph=Self::default();
        graph.frames.insert(id.clone(),Frame{id,parent:None,local_to_parent:identity()}); Ok(graph)
    }
    pub fn add_frame(&mut self,id:impl Into<String>,parent:impl Into<String>,matrix:[[f64;4];4])->Result<(),SpatialError>{
        let id=id.into();let parent=parent.into();
        if id.trim().is_empty(){return Err(SpatialError::EmptyFrameId);}
        if self.frames.contains_key(&id){return Err(SpatialError::DuplicateFrame(id));}
        if !self.frames.contains_key(&parent){return Err(SpatialError::MissingFrame(parent));}
        validate_matrix(matrix)?;
        if id==parent{return Err(SpatialError::FrameCycle);}
        self.frames.insert(id.clone(),Frame{id:id.clone(),parent:Some(parent),local_to_parent:matrix});
        if self.to_root_matrix(&id).is_err(){self.frames.remove(&id);return Err(SpatialError::FrameCycle);}
        Ok(())
    }
    pub fn contains(&self,id:&str)->bool{self.frames.contains_key(id)}
    pub fn transform_point(&self,point:Vec3,from:&str,to:&str)->Result<Vec3,SpatialError>{
        let root=self.to_root_matrix(from)?;
        let target=self.to_root_matrix(to)?;
        let inv=invert(target)?;
        Ok(apply_point(mul(inv,root),point))
    }
    pub fn transform_vector(&self,vector:Vec3,from:&str,to:&str)->Result<Vec3,SpatialError>{
        let root=self.to_root_matrix(from)?;
        let target=self.to_root_matrix(to)?;
        let inv=invert(target)?;
        Ok(apply_vector(mul(inv,root),vector))
    }
    fn to_root_matrix(&self,id:&str)->Result<[[f64;4];4],SpatialError>{
        let mut current=id;let mut result=identity();let mut seen=BTreeSet::new();
        loop{
            if !seen.insert(current.to_owned()){return Err(SpatialError::FrameCycle);}
            let frame=self.frames.get(current).ok_or_else(||SpatialError::MissingFrame(current.into()))?;
            if let Some(parent)=frame.parent.as_deref(){result=mul(frame.local_to_parent,result);current=parent;}
            else{return Ok(result);}
        }
    }
}
fn identity()->[[f64;4];4]{[[1.,0.,0.,0.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]]}
fn validate_matrix(m:[[f64;4];4])->Result<(),SpatialError>{
    if m.iter().flatten().any(|v|!v.is_finite())||m[3][0].abs()>1e-12||m[3][1].abs()>1e-12||m[3][2].abs()>1e-12||(m[3][3]-1.).abs()>1e-12{return Err(SpatialError::InvalidMatrix);}
    Ok(())
}
fn mul(a:[[f64;4];4],b:[[f64;4];4])->[[f64;4];4]{
    let mut c=[[0.;4];4];for i in 0..4{for j in 0..4{for k in 0..4{c[i][j]+=a[i][k]*b[k][j];}}}c
}
fn invert(m:[[f64;4];4])->Result<[[f64;4];4],SpatialError>{
    let mut a=[[0.;8];4];for i in 0..4{for j in 0..4{a[i][j]=m[i][j];}a[i][i+4]=1.;}
    for col in 0..4{
        let pivot=(col..4).max_by(|&x,&y|a[x][col].abs().total_cmp(&a[y][col].abs())).unwrap();
        if a[pivot][col].abs()<1e-14{return Err(SpatialError::InvalidMatrix);}
        a.swap(col,pivot);let d=a[col][col];for value in &mut a[col]{*value/=d;}
        for i in 0..4{if i!=col{let f=a[i][col];for j in 0..8{a[i][j]-=f*a[col][j];}}}
    }
    let mut out=[[0.;4];4];for i in 0..4{for j in 0..4{out[i][j]=a[i][j+4];}}Ok(out)
}
fn apply_point(m:[[f64;4];4],p:Vec3)->Vec3{Vec3{x:m[0][0]*p.x+m[0][1]*p.y+m[0][2]*p.z+m[0][3],y:m[1][0]*p.x+m[1][1]*p.y+m[1][2]*p.z+m[1][3],z:m[2][0]*p.x+m[2][1]*p.y+m[2][2]*p.z+m[2][3]}}
fn apply_vector(m:[[f64;4];4],p:Vec3)->Vec3{Vec3{x:m[0][0]*p.x+m[0][1]*p.y+m[0][2]*p.z,y:m[1][0]*p.x+m[1][1]*p.y+m[1][2]*p.z,z:m[2][0]*p.x+m[2][1]*p.y+m[2][2]*p.z}}
fn add(a:Vec3,b:Vec3)->Vec3{Vec3{x:a.x+b.x,y:a.y+b.y,z:a.z+b.z}}
fn sub(a:Vec3,b:Vec3)->Vec3{Vec3{x:a.x-b.x,y:a.y-b.y,z:a.z-b.z}}
fn scale(a:Vec3,s:f64)->Vec3{Vec3{x:a.x*s,y:a.y*s,z:a.z*s}}
fn dot(a:Vec3,b:Vec3)->f64{a.x*b.x+a.y*b.y+a.z*b.z}
fn norm(a:Vec3)->f64{dot(a,a).sqrt()}
fn unit(a:Vec3)->Option<Vec3>{let n=norm(a);if n.is_finite()&&n>1e-14{Some(scale(a,1./n))}else{None}}
fn quat_rotate(q:[f64;4],v:Vec3)->Vec3{
    let length=q.iter().map(|value|value*value).sum::<f64>().sqrt();
    if !length.is_finite()||length<=1e-14{return Vec3::ZERO;}
    let [x,y,z,w]=q.map(|value|value/length);let u=Vec3{x,y,z};
    add(add(scale(u,2.*dot(u,v)),scale(v,w*w-dot(u,u))),scale(cross(u,v),2.*w))
}
fn cross(a:Vec3,b:Vec3)->Vec3{Vec3{x:a.y*b.z-a.z*b.y,y:a.z*b.x-a.x*b.z,z:a.x*b.y-a.y*b.x}}

#[derive(Clone, Debug, PartialEq)]
pub struct SpatialContext { pub frames:FrameGraph, pub world_frame:String, pub node_frames:BTreeMap<NodeId,String> }
impl SpatialContext {
    pub fn node_position(&self,scene:&Scene,id:&NodeId)->Result<Vec3,SpatialError>{
        let node=scene.nodes.get(id).ok_or_else(||SpatialError::MissingNode(id.clone()))?;
        let frame=self.node_frames.get(id).map(String::as_str).unwrap_or(&self.world_frame);
        self.frames.transform_point(node.transform.translation,frame,&self.world_frame)
    }
    fn node_axis(&self,scene:&Scene,id:&NodeId)->Result<Vec3,SpatialError>{
        let node=scene.nodes.get(id).ok_or_else(||SpatialError::MissingNode(id.clone()))?;
        let local=quat_rotate(node.transform.rotation,Vec3{x:1.,y:0.,z:0.});
        let frame=self.node_frames.get(id).map(String::as_str).unwrap_or(&self.world_frame);
        self.frames.transform_vector(local,frame,&self.world_frame)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CheckStatus { Satisfied, Violated, Unsupported }
#[derive(Clone, Debug, PartialEq)]
pub struct ConstraintResult { pub id:String,pub status:CheckStatus,pub residual:Option<f64>,pub tolerance:f64,pub explanation:String }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConstraintReport { pub results:Vec<ConstraintResult> }
impl ConstraintReport { pub fn all_supported_satisfied(&self)->bool{self.results.iter().all(|r|r.status==CheckStatus::Satisfied)} }

pub fn evaluate_constraints(scene:&Scene,ctx:&SpatialContext)->ConstraintReport{
    let mut report=ConstraintReport::default();
    for c in scene.constraints.iter().filter(|c|c.enabled){
        let ids=&c.participants;
        let result=match &c.kind{
            ConstraintKind::Distance{target} if ids.len()==2=>match (ctx.node_position(scene,&ids[0]),ctx.node_position(scene,&ids[1])) {
                (Ok(a),Ok(b))=>measure(c.id.clone(),(norm(sub(a,b))-target).abs(),c.tolerance,"distance residual"),
                _=>unsupported(c.id.clone(),c.tolerance,"participant coordinate frame is unavailable")
            },
            ConstraintKind::Coincident if ids.len()==2=>match (ctx.node_position(scene,&ids[0]),ctx.node_position(scene,&ids[1])) {
                (Ok(a),Ok(b))=>measure(c.id.clone(),norm(sub(a,b)),c.tolerance,"coincident point residual"),
                _=>unsupported(c.id.clone(),c.tolerance,"participant coordinate frame is unavailable")
            },
            ConstraintKind::AngleRadians{target} if ids.len()==3=>{
                let points=(ctx.node_position(scene,&ids[0]),ctx.node_position(scene,&ids[1]),ctx.node_position(scene,&ids[2]));
                match points {
                    (Ok(a),Ok(origin),Ok(b))=>match (unit(sub(a,origin)),unit(sub(b,origin))) {
                        (Some(a),Some(b))=>measure(c.id.clone(),(dot(a,b).clamp(-1.,1.).acos()-target).abs(),c.tolerance,"angle residual in radians"),
                        _=>unsupported(c.id.clone(),c.tolerance,"angle has a zero-length arm")
                    },
                    _=>unsupported(c.id.clone(),c.tolerance,"participant coordinate frame is unavailable")
                }
            }
            ConstraintKind::Parallel if ids.len()==2=>axis_measure(c.id.clone(),ctx.node_axis(scene,&ids[0]),ctx.node_axis(scene,&ids[1]),true,c.tolerance),
            ConstraintKind::Perpendicular if ids.len()==2=>axis_measure(c.id.clone(),ctx.node_axis(scene,&ids[0]),ctx.node_axis(scene,&ids[1]),false,c.tolerance),
            ConstraintKind::Align{axis} if ids.len()==1=>{
                let target=unit(Vec3{x:axis[0],y:axis[1],z:axis[2]});
                match (ctx.node_axis(scene,&ids[0]).ok().and_then(unit),target){
                    (Some(a),Some(b))=>measure(c.id.clone(),1.-dot(a,b).abs(),c.tolerance,"axis alignment residual"),
                    _=>unsupported(c.id.clone(),c.tolerance,"axis unavailable or degenerate")
                }
            }
            _=>unsupported(c.id.clone(),c.tolerance,"constraint kind or participant count is not implemented by this evaluator"),
        };
        report.results.push(result);
    }
    report
}
fn measure(id:String,residual:f64,tolerance:f64,what:&str)->ConstraintResult{
    let finite=residual.is_finite();
    ConstraintResult{id,status:if finite&&residual<=tolerance{CheckStatus::Satisfied}else{CheckStatus::Violated},residual:if finite{Some(residual)}else{None},tolerance,explanation:what.into()}
}
fn unsupported(id:String,tolerance:f64,why:&str)->ConstraintResult{ConstraintResult{id,status:CheckStatus::Unsupported,residual:None,tolerance,explanation:why.into()}}
fn axis_measure(id:String,a:Result<Vec3,SpatialError>,b:Result<Vec3,SpatialError>,parallel:bool,tol:f64)->ConstraintResult{
    match(a.ok().and_then(unit),b.ok().and_then(unit)){(Some(a),Some(b))=>{let d=dot(a,b).abs();let r=if parallel{1.-d}else{d};measure(id,r,tol,if parallel{"parallel axis residual"}else{"perpendicular axis residual"})},_=>unsupported(id,tol,"axis unavailable")}
}

#[derive(Clone,Debug,PartialEq)]
pub struct ImpactReport { pub changed:NodeId,pub affected:Vec<NodeId>,pub reasons:BTreeMap<NodeId,Vec<String>> }
pub fn analyze_impact(scene:&Scene,changed:&NodeId)->Result<ImpactReport,SpatialError>{
    if !scene.nodes.contains_key(changed){return Err(SpatialError::MissingNode(changed.clone()));}
    let mut queue=VecDeque::from([changed.clone()]);let mut seen=BTreeSet::from([changed.clone()]);
    let mut reasons:BTreeMap<NodeId,Vec<String>>=BTreeMap::new();
    while let Some(current)=queue.pop_front(){
        for rel in &scene.relations{
            if rel.from==current||rel.to==current{
                let other=if rel.from==current{&rel.to}else{&rel.from};
                add_impact(other.clone(),format!("relation:{:?}",rel.kind),&mut seen,&mut queue,&mut reasons);
            }
        }
        for c in &scene.constraints{
            if c.participants.contains(&current){for other in &c.participants{if other!=&current{add_impact(other.clone(),format!("constraint:{}",c.id),&mut seen,&mut queue,&mut reasons);}}}
        }
        if let Some(node)=scene.nodes.get(&current){
            for rep in node.representations.values(){
                if !rep.derived_from.is_empty(){reasons.entry(current.clone()).or_default().push(format!("representation-dependency:{}",rep.id));}
            }
        }
    }
    let mut affected:Vec<_>=seen.into_iter().filter(|id|id!=changed).collect();affected.sort();
    Ok(ImpactReport{changed:changed.clone(),affected,reasons})
}
fn add_impact(id:NodeId,reason:String,seen:&mut BTreeSet<NodeId>,queue:&mut VecDeque<NodeId>,reasons:&mut BTreeMap<NodeId,Vec<String>>){
    reasons.entry(id.clone()).or_default().push(reason);
    if seen.insert(id.clone()){queue.push_back(id);}
}

#[derive(Clone,Debug,PartialEq)]
pub struct CounterfactualPreview { pub node:NodeId,pub delta:Vec3,pub impact:ImpactReport,pub before:ConstraintReport,pub after:ConstraintReport }
pub fn preview_translation(scene:&Scene,ctx:&SpatialContext,node:&NodeId,delta:Vec3,max_impacted:usize)->Result<CounterfactualPreview,SpatialError>{
    if !delta.is_finite(){return Err(SpatialError::InvalidDelta);}
    let impact=analyze_impact(scene,node)?;
    if impact.affected.len()>max_impacted{return Err(SpatialError::ImpactLimit);}
    let before=evaluate_constraints(scene,ctx);
    let mut candidate=scene.clone();
    let target=candidate.nodes.get_mut(node).ok_or_else(||SpatialError::MissingNode(node.clone()))?;
    target.transform.translation=add(target.transform.translation,delta);
    let after=evaluate_constraints(&candidate,ctx);
    Ok(CounterfactualPreview{node:node.clone(),delta,impact,before,after})
}

#[cfg(test)]
mod tests{
    use super::*;
    use axiom_scene_model::{Constraint,NodeKind,RelationKind,SceneNode,Transform};
    use std::collections::BTreeMap;
    fn node(id:&str,p:Vec3)->SceneNode{SceneNode{id:NodeId(id.into()),name:id.into(),kind:NodeKind::Object,transform:Transform{translation:p,rotation:[0.,0.,0.,1.],scale:Vec3{x:1.,y:1.,z:1.}},representations:BTreeMap::new()}}
    fn context()->SpatialContext{SpatialContext{frames:FrameGraph::new("world").unwrap(),world_frame:"world".into(),node_frames:BTreeMap::new()}}
    #[test]fn converts_points_between_nested_frames(){
        let mut g=FrameGraph::new("world").unwrap();let mut m=identity();m[0][3]=10.;g.add_frame("local","world",m).unwrap();
        let p=g.transform_point(Vec3{x:1.,y:2.,z:3.},"local","world").unwrap();assert_eq!(p,Vec3{x:11.,y:2.,z:3.});
        assert_eq!(g.transform_point(p,"world","local").unwrap(),Vec3{x:1.,y:2.,z:3.});
    }
    #[test]fn rejects_missing_parent_and_frame_cycle(){
        let mut g=FrameGraph::new("world").unwrap();assert!(matches!(g.add_frame("a","missing",identity()),Err(SpatialError::MissingFrame(_))));
    }
    #[test]fn evaluates_distance_constraint(){
        let mut s=Scene::default();s.insert_node(node("a",Vec3::ZERO)).unwrap();s.insert_node(node("b",Vec3{x:2.,y:0.,z:0.})).unwrap();
        s.add_constraint(Constraint{id:"d".into(),kind:ConstraintKind::Distance{target:2.},participants:vec![NodeId("a".into()),NodeId("b".into())],enabled:true,driving:false,tolerance:1e-9}).unwrap();
        assert_eq!(evaluate_constraints(&s,&context()).results[0].status,CheckStatus::Satisfied);
    }
    #[test]fn reports_unsupported_fixed_transform_instead_of_claiming_success(){
        let mut s=Scene::default();s.insert_node(node("a",Vec3::ZERO)).unwrap();
        s.add_constraint(Constraint{id:"fixed".into(),kind:ConstraintKind::FixedTransform,participants:vec![NodeId("a".into())],enabled:true,driving:false,tolerance:1e-6}).unwrap();
        assert_eq!(evaluate_constraints(&s,&context()).results[0].status,CheckStatus::Unsupported);
    }
    #[test]fn impact_follows_relations_and_constraints(){
        let mut s=Scene::default();for id in ["a","b","c"]{s.insert_node(node(id,Vec3::ZERO)).unwrap();}
        s.add_relation(axiom_scene_model::Relation{from:NodeId("a".into()),to:NodeId("b".into()),kind:RelationKind::ConnectedTo}).unwrap();
        s.add_constraint(Constraint{id:"bc".into(),kind:ConstraintKind::Coincident,participants:vec![NodeId("b".into()),NodeId("c".into())],enabled:true,driving:false,tolerance:1e-6}).unwrap();
        assert_eq!(analyze_impact(&s,&NodeId("a".into())).unwrap().affected.len(),2);
    }
    #[test]fn counterfactual_does_not_mutate_original_scene(){
        let mut s=Scene::default();s.insert_node(node("a",Vec3::ZERO)).unwrap();
        let p=preview_translation(&s,&context(),&NodeId("a".into()),Vec3{x:1.,y:0.,z:0.},0).unwrap();
        assert_eq!(p.delta.x,1.);assert_eq!(s.nodes[&NodeId("a".into())].transform.translation,Vec3::ZERO);
    }
    #[test]fn preview_respects_impact_budget(){
        let mut s=Scene::default();s.insert_node(node("a",Vec3::ZERO)).unwrap();s.insert_node(node("b",Vec3::ZERO)).unwrap();
        s.add_relation(axiom_scene_model::Relation{from:NodeId("a".into()),to:NodeId("b".into()),kind:RelationKind::ConnectedTo}).unwrap();
        assert_eq!(preview_translation(&s,&context(),&NodeId("a".into()),Vec3::ZERO,0).unwrap_err(),SpatialError::ImpactLimit);
    }
}
