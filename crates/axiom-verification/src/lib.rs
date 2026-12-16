//! Reproducible geometric, scalar numerical, visual and timing reports.
use axiom_geometry::{IssueSeverity, Mesh, Tolerance};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub struct MeshReport {
    pub valid: bool, pub vertex_count: usize, pub face_count: usize, pub edge_count: usize,
    pub boundary_edges: usize, pub non_manifold_edges: usize, pub invalid_faces: usize,
    pub surface_area: Option<f64>, pub signed_volume: Option<f64>, pub issues: Vec<String>,
}
pub fn verify_mesh(mesh:&Mesh,tolerance:Tolerance)->MeshReport{
    let validation=mesh.validate(tolerance);let topology=mesh.topology();
    let issues=validation.issues.iter().map(|i|format!("{:?}:{}:{}",i.severity,i.code,i.message)).collect();
    MeshReport{valid:validation.is_valid(),vertex_count:topology.vertex_count,face_count:topology.face_count,
        edge_count:topology.edge_count,boundary_edges:topology.boundary_edges,
        non_manifold_edges:topology.non_manifold_edges,invalid_faces:topology.invalid_faces,
        surface_area:mesh.surface_area().ok(),signed_volume:mesh.signed_volume().ok(),issues}
}

#[derive(Clone, Debug, PartialEq)]
pub struct NumericComparison { pub expected:f64,pub actual:f64,pub absolute_error:f64,pub allowed_error:f64,pub passed:bool }
pub fn compare_scalar(expected:f64,actual:f64,absolute_tolerance:f64,relative_tolerance:f64)->Option<NumericComparison>{
    if !expected.is_finite()||!actual.is_finite()||!absolute_tolerance.is_finite()||!relative_tolerance.is_finite()||absolute_tolerance<0.||relative_tolerance<0.{return None;}
    let error=(expected-actual).abs();let allowed=absolute_tolerance+relative_tolerance*expected.abs().max(actual.abs());
    Some(NumericComparison{expected,actual,absolute_error:error,allowed_error:allowed,passed:error<=allowed})
}

#[derive(Clone, Debug, PartialEq)]
pub struct VisualDiffReport {
    pub width:u32,pub height:u32,pub compared_pixels:u64,pub changed_pixels:u64,
    pub changed_fraction:f64,pub mean_absolute_error:f64,pub root_mean_square_error:f64,
    pub maximum_channel_error:u8,
}
pub fn compare_rgba(width:u32,height:u32,reference:&[u8],candidate:&[u8],channel_threshold:u8)->Option<VisualDiffReport>{
    let expected=(width as usize).checked_mul(height as usize)?.checked_mul(4)?;
    if width==0||height==0||reference.len()!=expected||candidate.len()!=expected{return None;}
    let mut changed=0u64;let mut abs_sum=0f64;let mut square_sum=0f64;let mut max_error=0u8;
    for pixel in 0..(width as usize*height as usize){
        let mut pixel_changed=false;
        for channel in 0..4{
            let index=pixel*4+channel;let error=reference[index].abs_diff(candidate[index]);
            max_error=max_error.max(error);abs_sum+=f64::from(error);square_sum+=f64::from(error)*f64::from(error);
            if error>channel_threshold{pixel_changed=true;}
        }
        if pixel_changed{changed+=1;}
    }
    let channels=expected as f64;
    Some(VisualDiffReport{width,height,compared_pixels:(width as u64)*(height as u64),changed_pixels:changed,
        changed_fraction:changed as f64/(width as f64*height as f64),mean_absolute_error:abs_sum/channels,
        root_mean_square_error:(square_sum/channels).sqrt(),maximum_channel_error:max_error})
}

#[derive(Clone, Debug, PartialEq)]
pub struct BenchmarkReport {
    pub name:String,pub warmup_iterations:usize,pub measured_iterations:usize,
    pub median:Duration,pub p95:Duration,pub min:Duration,pub max:Duration,
    pub operations_per_second:f64,
}
pub fn benchmark<F:FnMut()>(name:impl Into<String>,warmups:usize,iterations:usize,mut operation:F)->Option<BenchmarkReport>{
    if iterations==0{return None;}
    for _ in 0..warmups{operation();}
    let mut samples=Vec::with_capacity(iterations);
    for _ in 0..iterations{let start=Instant::now();operation();samples.push(start.elapsed());}
    samples.sort_unstable();
    let total:Duration=samples.iter().copied().sum();
    let median=samples[iterations/2];let p95=samples[((iterations-1)*95)/100];
    let mean=total.as_secs_f64()/iterations as f64;
    Some(BenchmarkReport{name:name.into(),warmup_iterations:warmups,measured_iterations:iterations,
        median,p95,min:samples[0],max:samples[iterations-1],
        operations_per_second:if mean>0.0{1.0/mean}else{f64::INFINITY}})
}

#[cfg(test)]
mod tests{
    use super::*;
    use axiom_geometry::{Mesh,Point3};
    fn tetra()->Mesh{Mesh::new(vec![Point3::ORIGIN,Point3{x:1.,y:0.,z:0.},Point3{x:0.,y:1.,z:0.},Point3{x:0.,y:0.,z:1.}],vec![[0,2,1],[0,1,3],[0,3,2],[1,2,3]])}
    #[test]fn verifies_closed_tetrahedron(){let r=verify_mesh(&tetra(),Tolerance::default());assert!(r.valid);assert_eq!(r.boundary_edges,0);assert!((r.signed_volume.unwrap()-1./6.).abs()<1e-12);}
    #[test]fn scalar_comparison_uses_absolute_and_relative_tolerance(){assert!(compare_scalar(100.,100.01,1e-4,1e-4).unwrap().passed);assert!(!compare_scalar(1.,1.1,1e-4,1e-4).unwrap().passed);}
    #[test]fn scalar_comparison_rejects_invalid_values(){assert!(compare_scalar(f64::NAN,1.,0.,0.).is_none());}
    #[test]fn visual_diff_reports_exact_pixel_changes(){let a=[0u8;8];let b=[0u8,0,0,0,255,0,0,255];let r=compare_rgba(2,1,&a,&b,0).unwrap();assert_eq!(r.changed_pixels,1);assert_eq!(r.maximum_channel_error,255);}
    #[test]fn visual_diff_rejects_mismatched_buffers(){assert!(compare_rgba(2,2,&[0;4],&[0;4],0).is_none());}
    #[test]fn benchmark_records_requested_samples(){let mut n=0;let r=benchmark("increment",2,5,||n+=1).unwrap();assert_eq!(n,7);assert_eq!(r.measured_iterations,5);assert!(r.max>=r.min);}
    #[test]fn benchmark_rejects_zero_iterations(){assert!(benchmark("none",0,0,||{}).is_none());}
}
