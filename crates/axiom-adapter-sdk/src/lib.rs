//! Versioned capability contract for external application adapters.
use serde::{Deserialize,Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Clone,Copy,Debug,Eq,PartialEq,Ord,PartialOrd,Serialize,Deserialize)]
pub struct ApiVersion{pub major:u16,pub minor:u16,pub patch:u16}
impl ApiVersion{pub const V1:Self=Self{major:1,minor:0,patch:0};pub fn compatible_with(self,host:Self)->bool{self.major==host.major&&self.minor<=host.minor}}
#[derive(Clone,Debug,Eq,PartialEq,Ord,PartialOrd,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum AdapterFeature{SceneRead,SceneWrite,MeshRead,MeshWrite,TransformWrite,RenderCapture,ProjectSave,Materials,Animation,Simulation}
#[derive(Clone,Debug,Eq,PartialEq,Serialize,Deserialize)]
pub struct AdapterDescriptor{
 pub sdk_version:ApiVersion,pub adapter_id:String,pub display_name:String,
 pub application:String,pub application_version:String,pub features:BTreeSet<AdapterFeature>,
 pub limitations:Vec<String>,
}
impl AdapterDescriptor{
 pub fn validate(&self)->Result<(),SdkError>{
  if self.adapter_id.trim().is_empty()||self.display_name.trim().is_empty()||self.application.trim().is_empty()||self.application_version.trim().is_empty(){return Err(SdkError::InvalidDescriptor);}
  if self.limitations.iter().any(|s|s.trim().is_empty()){return Err(SdkError::InvalidDescriptor);}
  Ok(())
 }
 pub fn negotiate(&self,host:ApiVersion,required:&BTreeSet<AdapterFeature>)->Result<NegotiatedCapabilities,SdkError>{
  self.validate()?;
  if !self.sdk_version.compatible_with(host){return Err(SdkError::IncompatibleSdk{adapter:self.sdk_version,host});}
  let missing=required.difference(&self.features).cloned().collect::<BTreeSet<_>>();
  Ok(NegotiatedCapabilities{adapter_id:self.adapter_id.clone(),available:self.features.clone(),missing,compatible:true})
 }
}
#[derive(Clone,Debug,Eq,PartialEq)]
pub struct NegotiatedCapabilities{pub adapter_id:String,pub available:BTreeSet<AdapterFeature>,pub missing:BTreeSet<AdapterFeature>,pub compatible:bool}
impl NegotiatedCapabilities{pub fn supports_all_required(&self)->bool{self.compatible&&self.missing.is_empty()}}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct AdapterRequest{pub request_id:String,pub operation:String,#[serde(default)]pub payload:Value}
#[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
pub struct AdapterResponse{pub request_id:String,pub ok:bool,#[serde(default)]pub payload:Value,#[serde(default)]pub error:Option<AdapterFailure>}
#[derive(Clone,Debug,Eq,PartialEq,Serialize,Deserialize)]
pub struct AdapterFailure{pub code:String,pub message:String}
pub trait Adapter{
 fn descriptor(&self)->&AdapterDescriptor;
 fn execute(&mut self,request:AdapterRequest)->AdapterResponse;
}
#[derive(Clone,Debug,Eq,PartialEq)]
pub enum SdkError{InvalidDescriptor,IncompatibleSdk{adapter:ApiVersion,host:ApiVersion}}

#[cfg(test)]
mod tests{
 use super::*;
 fn descriptor()->AdapterDescriptor{AdapterDescriptor{sdk_version:ApiVersion::V1,adapter_id:"example.blender".into(),display_name:"Blender".into(),application:"Blender".into(),application_version:"4.2".into(),features:BTreeSet::from([AdapterFeature::SceneRead,AdapterFeature::MeshRead]),limitations:vec!["No B-Rep round-trip".into()]}}
 #[test]fn negotiates_required_capabilities(){let d=descriptor();let req=BTreeSet::from([AdapterFeature::SceneRead]);assert!(d.negotiate(ApiVersion::V1,&req).unwrap().supports_all_required());}
 #[test]fn reports_missing_features_without_false_support(){let d=descriptor();let req=BTreeSet::from([AdapterFeature::SceneWrite]);let n=d.negotiate(ApiVersion::V1,&req).unwrap();assert!(!n.supports_all_required());assert!(n.missing.contains(&AdapterFeature::SceneWrite));}
 #[test]fn rejects_major_version_mismatch(){let d=descriptor();let host=ApiVersion{major:2,minor:0,patch:0};assert!(matches!(d.negotiate(host,&BTreeSet::new()),Err(SdkError::IncompatibleSdk{..})));}
 #[test]fn rejects_incomplete_descriptor(){let mut d=descriptor();d.adapter_id.clear();assert_eq!(d.validate(),Err(SdkError::InvalidDescriptor));}
 #[test]fn minor_sdk_versions_are_forward_compatible_only(){assert!(ApiVersion{major:1,minor:1,patch:0}.compatible_with(ApiVersion{major:1,minor:2,patch:0}));assert!(!ApiVersion{major:1,minor:3,patch:0}.compatible_with(ApiVersion::V1));}
}
