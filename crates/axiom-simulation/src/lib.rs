//! Fixed-step rigid-body simulation adapter backed by Rapier 3D.
use rapier3d::prelude::*;
use std::collections::BTreeMap;

#[derive(Clone,Debug,PartialEq)]
pub struct SimulationConfig { pub gravity:[f32;3],pub timestep:f32,pub max_steps:usize }
impl Default for SimulationConfig{fn default()->Self{Self{gravity:[0.,-9.81,0.],timestep:1.0/60.0,max_steps:100_000}}}
#[derive(Clone,Debug,PartialEq)]
pub struct BodySpec { pub id:String,pub translation:[f32;3],pub half_extents:[f32;3],pub dynamic:bool,pub mass:f32 }
#[derive(Clone,Debug,PartialEq)]
pub struct BodyState { pub id:String,pub translation:[f32;3],pub rotation:[f32;4],pub linear_velocity:[f32;3] }
#[derive(Clone,Debug,PartialEq)]
pub struct SimulationReport { pub steps:usize,pub timestep:f32,pub bodies:Vec<BodyState>,pub all_finite:bool }
#[derive(Clone,Debug,Eq,PartialEq)]
pub enum SimulationError { InvalidConfig,InvalidBody(String),DuplicateBody(String),StepLimit,UnknownBody(String) }

pub struct SimulationWorld {
    config:SimulationConfig,pipeline:PhysicsPipeline,islands:IslandManager,broad_phase:BroadPhaseMultiSap,
    narrow_phase:NarrowPhase,bodies:RigidBodySet,colliders:ColliderSet,
    impulse_joints:ImpulseJointSet,multibody_joints:MultibodyJointSet,ccd_solver:CCDSolver,
    handles:BTreeMap<String,RigidBodyHandle>,steps:usize,
}
impl SimulationWorld {
    pub fn new(config:SimulationConfig)->Result<Self,SimulationError>{
        if config.gravity.iter().any(|v|!v.is_finite())||!config.timestep.is_finite()||config.timestep<=0.||config.max_steps==0{return Err(SimulationError::InvalidConfig);}
        let mut params=IntegrationParameters::default();params.dt=config.timestep;
        let _=params;
        Ok(Self{config,pipeline:PhysicsPipeline::new(),islands:IslandManager::new(),
            broad_phase:BroadPhaseMultiSap::new(),narrow_phase:NarrowPhase::new(),
            bodies:RigidBodySet::new(),colliders:ColliderSet::new(),
            impulse_joints:ImpulseJointSet::new(),multibody_joints:MultibodyJointSet::new(),
            ccd_solver:CCDSolver::new(),handles:BTreeMap::new(),steps:0})
    }
    pub fn add_box(&mut self,spec:BodySpec)->Result<(),SimulationError>{
        if spec.id.trim().is_empty()||spec.translation.iter().any(|v|!v.is_finite())
            ||spec.half_extents.iter().any(|v|!v.is_finite()||*v<=0.)
            ||!spec.mass.is_finite()||spec.mass<=0.{return Err(SimulationError::InvalidBody(spec.id));}
        if self.handles.contains_key(&spec.id){return Err(SimulationError::DuplicateBody(spec.id));}
        let position=vector![spec.translation[0],spec.translation[1],spec.translation[2]];
        let rb=if spec.dynamic{RigidBodyBuilder::dynamic().translation(position).additional_mass(spec.mass).build()}
            else{RigidBodyBuilder::fixed().translation(position).build()};
        let handle=self.bodies.insert(rb);
        let collider=ColliderBuilder::cuboid(spec.half_extents[0],spec.half_extents[1],spec.half_extents[2]).build();
        self.colliders.insert_with_parent(collider,handle,&mut self.bodies);
        self.handles.insert(spec.id,handle);Ok(())
    }
    pub fn step(&mut self,count:usize)->Result<SimulationReport,SimulationError>{
        if count>self.config.max_steps.saturating_sub(self.steps){return Err(SimulationError::StepLimit);}
        let gravity=vector![self.config.gravity[0],self.config.gravity[1],self.config.gravity[2]];
        let mut params=IntegrationParameters::default();params.dt=self.config.timestep;
        for _ in 0..count{
            self.pipeline.step(&gravity,&params,&mut self.islands,&mut self.broad_phase,&mut self.narrow_phase,
                &mut self.bodies,&mut self.colliders,&mut self.impulse_joints,&mut self.multibody_joints,
                &mut self.ccd_solver,&(),&());
            self.steps+=1;
        }
        Ok(self.report())
    }
    pub fn body_state(&self,id:&str)->Result<BodyState,SimulationError>{
        let handle=self.handles.get(id).ok_or_else(||SimulationError::UnknownBody(id.into()))?;
        let body=self.bodies.get(*handle).ok_or_else(||SimulationError::UnknownBody(id.into()))?;
        let p=body.translation();let q=body.rotation();let v=body.linvel();
        Ok(BodyState{id:id.into(),translation:[p.x,p.y,p.z],rotation:[q.i,q.j,q.k,q.w],linear_velocity:[v.x,v.y,v.z]})
    }
    pub fn report(&self)->SimulationReport{
        let bodies:Vec<_>=self.handles.keys().filter_map(|id|self.body_state(id).ok()).collect();
        let all_finite=bodies.iter().all(|b|b.translation.iter().chain(b.rotation.iter()).chain(b.linear_velocity.iter()).all(|v|v.is_finite()));
        SimulationReport{steps:self.steps,timestep:self.config.timestep,bodies,all_finite}
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    fn body(id:&str,y:f32,dynamic:bool)->BodySpec{BodySpec{id:id.into(),translation:[0.,y,0.],half_extents:[0.5;3],dynamic,mass:1.}}
    #[test]fn dynamic_body_falls_under_gravity(){
        let mut w=SimulationWorld::new(SimulationConfig::default()).unwrap();
        w.add_box(body("falling",5.,true)).unwrap();let before=w.body_state("falling").unwrap().translation[1];
        let report=w.step(60).unwrap();let after=report.bodies[0].translation[1];
        assert!(after<before);assert!(report.all_finite);assert_eq!(report.steps,60);
    }
    #[test]fn static_body_remains_fixed(){
        let mut w=SimulationWorld::new(SimulationConfig::default()).unwrap();w.add_box(body("floor",0.,false)).unwrap();
        w.step(30).unwrap();assert_eq!(w.body_state("floor").unwrap().translation,[0.,0.,0.]);
    }
    #[test]fn rejects_invalid_configuration_and_body(){
        assert!(matches!(SimulationWorld::new(SimulationConfig{timestep:0.,..SimulationConfig::default()}),Err(SimulationError::InvalidConfig)));
        let mut w=SimulationWorld::new(SimulationConfig::default()).unwrap();assert!(matches!(w.add_box(body("bad",-1.,true)).map(|_|()),Ok(())));
        assert!(matches!(w.add_box(BodySpec{half_extents:[0.,1.,1.],..body("bad2",0.,true)}),Err(SimulationError::InvalidBody(_))));
    }
    #[test]fn rejects_step_budget_overrun(){
        let mut w=SimulationWorld::new(SimulationConfig{max_steps:2,..SimulationConfig::default()}).unwrap();
        assert_eq!(w.step(3).unwrap_err(),SimulationError::StepLimit);
    }
    #[test]fn rejects_duplicate_body_ids(){
        let mut w=SimulationWorld::new(SimulationConfig::default()).unwrap();w.add_box(body("a",0.,false)).unwrap();
        assert_eq!(w.add_box(body("a",1.,false)).unwrap_err(),SimulationError::DuplicateBody("a".into()));
    }
}
