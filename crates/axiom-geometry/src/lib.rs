//! Geometry contracts and the first deterministic polygon-mesh backend.
//!
//! The scene model remains representation-neutral. This crate owns geometry
//! values, explicit units/frames, conversion provenance, mesh operations and
//! validation. It deliberately does not claim to implement B-Rep, SDF or CAD
//! kernels.
use axiom_scene_model::RepresentationKind;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tolerance {
    pub absolute: f64,
    pub relative: f64,
}
impl Default for Tolerance {
    fn default() -> Self { Self { absolute: 1.0e-9, relative: 1.0e-9 } }
}
impl Tolerance {
    pub fn validate(self) -> Result<(), GeometryError> {
        if !self.absolute.is_finite() || !self.relative.is_finite()
            || self.absolute < 0.0 || self.relative < 0.0 {
            return Err(GeometryError::InvalidTolerance);
        }
        Ok(())
    }
    pub fn threshold(self, scale: f64) -> f64 {
        self.absolute + self.relative * scale.abs()
    }
    pub fn nearly_equal(self, a: f64, b: f64) -> bool {
        (a - b).abs() <= self.threshold(a.abs().max(b.abs()))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Approximation { Exact, Bounded, Heuristic, Lossy, Unknown }

#[derive(Clone, Debug, PartialEq)]
pub struct ConversionSpec {
    pub from: RepresentationKind,
    pub to: RepresentationKind,
    pub tolerance: Option<Tolerance>,
    pub approximation: Approximation,
    pub preserves_topology: bool,
    pub preserves_parameters: bool,
}
impl ConversionSpec {
    pub fn validate(&self) -> Result<(), GeometryError> {
        if self.from == self.to { return Err(GeometryError::NoOpConversion); }
        if let Some(tolerance) = self.tolerance { tolerance.validate()?; }
        if self.approximation == Approximation::Exact && self.tolerance.is_some() {
            return Err(GeometryError::ExactConversionCannotDeclareApproximationTolerance);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConversionRecord {
    pub spec: ConversionSpec,
    pub source_revision: u64,
    pub output_revision: u64,
    pub source_frame: String,
    pub target_frame: String,
    pub source_units: String,
    pub target_units: String,
    pub information_loss: Vec<String>,
    pub tool: String,
}
impl ConversionRecord {
    pub fn validate(&self) -> Result<(), GeometryError> {
        self.spec.validate()?;
        if self.source_frame.trim().is_empty() || self.target_frame.trim().is_empty()
            || self.source_units.trim().is_empty() || self.target_units.trim().is_empty()
            || self.tool.trim().is_empty() {
            return Err(GeometryError::InvalidMetadata);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GeometryError {
    InvalidTolerance,
    UnsupportedConversion,
    MissingKernel,
    InvalidInput,
    NoOpConversion,
    ExactConversionCannotDeclareApproximationTolerance,
    InvalidMetadata,
    InvalidUnit,
    NonFiniteValue,
    SingularTransform,
    InvalidMesh,
}

pub trait GeometryKernel {
    fn name(&self) -> &'static str;
    fn supports(&self, kind: &RepresentationKind) -> bool;
    fn can_convert(&self, from: &RepresentationKind, to: &RepresentationKind) -> bool;
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector3 { pub x: f64, pub y: f64, pub z: f64 }
impl Vector3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const X: Self = Self { x: 1.0, y: 0.0, z: 0.0 };
    pub const Y: Self = Self { x: 0.0, y: 1.0, z: 0.0 };
    pub const Z: Self = Self { x: 0.0, y: 0.0, z: 1.0 };
    pub fn dot(self, rhs: Self) -> f64 { self.x*rhs.x + self.y*rhs.y + self.z*rhs.z }
    pub fn cross(self, rhs: Self) -> Self {
        Self { x: self.y*rhs.z-self.z*rhs.y, y: self.z*rhs.x-self.x*rhs.z, z: self.x*rhs.y-self.y*rhs.x }
    }
    pub fn length_squared(self) -> f64 { self.dot(self) }
    pub fn length(self) -> f64 { self.length_squared().sqrt() }
    pub fn normalized(self, tolerance: Tolerance) -> Result<Self, GeometryError> {
        tolerance.validate()?;
        let length = self.length();
        if !length.is_finite() { return Err(GeometryError::NonFiniteValue); }
        if length <= tolerance.absolute { return Err(GeometryError::InvalidInput); }
        Ok(self / length)
    }
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}
impl std::ops::Add for Vector3 { type Output=Self; fn add(self,r:Self)->Self { Self{x:self.x+r.x,y:self.y+r.y,z:self.z+r.z} } }
impl std::ops::Sub for Vector3 { type Output=Self; fn sub(self,r:Self)->Self { Self{x:self.x-r.x,y:self.y-r.y,z:self.z-r.z} } }
impl std::ops::Mul<f64> for Vector3 { type Output=Self; fn mul(self,s:f64)->Self { Self{x:self.x*s,y:self.y*s,z:self.z*s} } }
impl std::ops::Div<f64> for Vector3 { type Output=Self; fn div(self,s:f64)->Self { Self{x:self.x/s,y:self.y/s,z:self.z/s} } }
impl std::ops::Neg for Vector3 { type Output=Self; fn neg(self)->Self { self * -1.0 } }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3 { pub x: f64, pub y: f64, pub z: f64 }
impl Point3 {
    pub const ORIGIN: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
    pub fn distance(self, rhs: Self) -> f64 { (self-rhs).length() }
}
impl std::ops::Add<Vector3> for Point3 { type Output=Self; fn add(self,v:Vector3)->Self { Self{x:self.x+v.x,y:self.y+v.y,z:self.z+v.z} } }
impl std::ops::Sub<Vector3> for Point3 { type Output=Self; fn sub(self,v:Vector3)->Self { Self{x:self.x-v.x,y:self.y-v.y,z:self.z-v.z} } }
impl std::ops::Sub<Point3> for Point3 { type Output=Vector3; fn sub(self,p:Point3)->Vector3 { Vector3{x:self.x-p.x,y:self.y-p.y,z:self.z-p.z} } }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LinearUnit { Meter, Centimeter, Millimeter, Kilometer, Inch, Foot }
impl LinearUnit {
    pub fn meters_per_unit(self) -> f64 {
        match self { Self::Meter=>1.0, Self::Centimeter=>0.01, Self::Millimeter=>0.001,
            Self::Kilometer=>1000.0, Self::Inch=>0.0254, Self::Foot=>0.3048 }
    }
    pub fn convert_value(value:f64, from:Self, to:Self) -> Result<f64,GeometryError> {
        if !value.is_finite() { return Err(GeometryError::NonFiniteValue); }
        Ok(value * from.meters_per_unit() / to.meters_per_unit())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct CoordinateFrameId(pub String);
impl CoordinateFrameId {
    pub fn new(value:impl Into<String>) -> Result<Self,GeometryError> {
        let value=value.into();
        if value.trim().is_empty() { return Err(GeometryError::InvalidMetadata); }
        Ok(Self(value))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform3 { pub matrix: [[f64;4];4] }
impl Default for Transform3 {
    fn default()->Self { Self { matrix:[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]] } }
}
impl Transform3 {
    pub fn validate(self, tolerance:Tolerance)->Result<(),GeometryError> {
        tolerance.validate()?;
        if self.matrix.iter().flatten().any(|v|!v.is_finite()) { return Err(GeometryError::NonFiniteValue); }
        if !tolerance.nearly_equal(self.matrix[3][0],0.0)
            || !tolerance.nearly_equal(self.matrix[3][1],0.0)
            || !tolerance.nearly_equal(self.matrix[3][2],0.0)
            || !tolerance.nearly_equal(self.matrix[3][3],1.0) {
            return Err(GeometryError::InvalidInput);
        }
        if self.linear_determinant().abs() <= tolerance.absolute { return Err(GeometryError::SingularTransform); }
        Ok(())
    }
    pub fn linear_determinant(self)->f64 {
        let m=self.matrix;
        m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
        -m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
        +m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0])
    }
    pub fn transform_point(self,p:Point3)->Point3 {
        let m=self.matrix;
        Point3{x:m[0][0]*p.x+m[0][1]*p.y+m[0][2]*p.z+m[0][3],
            y:m[1][0]*p.x+m[1][1]*p.y+m[1][2]*p.z+m[1][3],
            z:m[2][0]*p.x+m[2][1]*p.y+m[2][2]*p.z+m[2][3]}
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb { pub min: Point3, pub max: Point3 }
impl Aabb {
    pub fn from_points(points:&[Point3])->Result<Self,GeometryError> {
        let first=*points.first().ok_or(GeometryError::InvalidInput)?;
        if !first.is_finite() { return Err(GeometryError::NonFiniteValue); }
        let mut bounds=Self{min:first,max:first};
        for p in &points[1..] {
            if !p.is_finite() { return Err(GeometryError::NonFiniteValue); }
            bounds.min.x=bounds.min.x.min(p.x); bounds.min.y=bounds.min.y.min(p.y); bounds.min.z=bounds.min.z.min(p.z);
            bounds.max.x=bounds.max.x.max(p.x); bounds.max.y=bounds.max.y.max(p.y); bounds.max.z=bounds.max.z.max(p.z);
        }
        Ok(bounds)
    }
    pub fn extent(self)->Vector3 { self.max-self.min }
    pub fn center(self)->Point3 { self.min+self.extent()*0.5 }
    pub fn contains(self,p:Point3,tolerance:Tolerance)->bool {
        p.x>=self.min.x-tolerance.absolute && p.x<=self.max.x+tolerance.absolute
        && p.y>=self.min.y-tolerance.absolute && p.y<=self.max.y+tolerance.absolute
        && p.z>=self.min.z-tolerance.absolute && p.z<=self.max.z+tolerance.absolute
    }
    pub fn intersects(self,rhs:Self,tolerance:Tolerance)->bool {
        self.min.x<=rhs.max.x+tolerance.absolute && self.max.x+tolerance.absolute>=rhs.min.x
        && self.min.y<=rhs.max.y+tolerance.absolute && self.max.y+tolerance.absolute>=rhs.min.y
        && self.min.z<=rhs.max.z+tolerance.absolute && self.max.z+tolerance.absolute>=rhs.min.z
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray3 { pub origin:Point3, pub direction:Vector3 }
impl Ray3 {
    pub fn validate(self,tolerance:Tolerance)->Result<(),GeometryError> {
        if !self.origin.is_finite() || !self.direction.is_finite() { return Err(GeometryError::NonFiniteValue); }
        self.direction.normalized(tolerance).map(|_|())
    }
    pub fn at(self,distance:f64)->Result<Point3,GeometryError> {
        if !distance.is_finite() { return Err(GeometryError::NonFiniteValue); }
        Ok(self.origin+self.direction*distance)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triangle3 { pub a:Point3, pub b:Point3, pub c:Point3 }
impl Triangle3 {
    pub fn area(self)->f64 { (self.b-self.a).cross(self.c-self.a).length()*0.5 }
    pub fn normal(self,tolerance:Tolerance)->Result<Vector3,GeometryError> {
        (self.b-self.a).cross(self.c-self.a).normalized(tolerance)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mesh { pub vertices:Vec<Point3>, pub triangles:Vec<[u32;3]> }
impl Mesh {
    pub fn new(vertices:Vec<Point3>,triangles:Vec<[u32;3]>)->Self { Self{vertices,triangles} }
    pub fn validate(&self,tolerance:Tolerance)->ValidationReport {
        let mut report=ValidationReport::default();
        if let Err(error)=tolerance.validate() {
            report.issues.push(ValidationIssue::error("invalid_tolerance",format!("{error:?}")));
            return report;
        }
        if self.vertices.is_empty() { report.issues.push(ValidationIssue::error("empty_vertices","Mesh has no vertices")); }
        if self.triangles.is_empty() { report.issues.push(ValidationIssue::error("empty_faces","Mesh has no triangles")); }
        for (index,p) in self.vertices.iter().enumerate() {
            if !p.is_finite() { report.issues.push(ValidationIssue::error("non_finite_vertex",format!("Vertex {index} is not finite"))); }
        }
        let mut edges:BTreeMap<(u32,u32),Vec<(u32,u32)>>=BTreeMap::new();
        for (face,tri) in self.triangles.iter().enumerate() {
            if tri.iter().any(|i|*i as usize>=self.vertices.len()) {
                report.issues.push(ValidationIssue::error("index_out_of_bounds",format!("Triangle {face} references a missing vertex")));
                continue;
            }
            if tri[0]==tri[1] || tri[1]==tri[2] || tri[2]==tri[0] {
                report.issues.push(ValidationIssue::error("repeated_face_index",format!("Triangle {face} repeats a vertex index")));
                continue;
            }
            let t=Triangle3{a:self.vertices[tri[0] as usize],b:self.vertices[tri[1] as usize],c:self.vertices[tri[2] as usize]};
            if t.area()<=tolerance.absolute {
                report.issues.push(ValidationIssue::warning("degenerate_triangle",format!("Triangle {face} has negligible area")));
            }
            for (a,b) in [(tri[0],tri[1]),(tri[1],tri[2]),(tri[2],tri[0])] {
                edges.entry((a.min(b),a.max(b))).or_default().push((a,b));
            }
        }
        for (edge,directions) in &edges {
            if directions.len()==1 {
                report.issues.push(ValidationIssue::warning("boundary_edge",format!("Edge {:?} belongs to one face",edge)));
            } else if directions.len()>2 {
                report.issues.push(ValidationIssue::error("non_manifold_edge",format!("Edge {:?} belongs to {} faces",edge,directions.len())));
            } else if directions[0]==directions[1] {
                report.issues.push(ValidationIssue::warning("inconsistent_winding",format!("Adjacent faces use edge {:?} in the same direction",edge)));
            }
        }
        report
    }
    pub fn topology(&self)->TopologyReport {
        let mut edges:BTreeMap<(u32,u32),Vec<(u32,u32)>>=BTreeMap::new();
        let mut invalid_faces=0;
        for tri in &self.triangles {
            if tri.iter().any(|i|*i as usize>=self.vertices.len()) { invalid_faces+=1; continue; }
            for (a,b) in [(tri[0],tri[1]),(tri[1],tri[2]),(tri[2],tri[0])] {
                edges.entry((a.min(b),a.max(b))).or_default().push((a,b));
            }
        }
        let boundary_edges=edges.values().filter(|v|v.len()==1).count();
        let non_manifold_edges=edges.values().filter(|v|v.len()>2).count();
        let inconsistent_winding_edges=edges.values().filter(|v|v.len()==2&&v[0]==v[1]).count();
        TopologyReport{vertex_count:self.vertices.len(),face_count:self.triangles.len(),edge_count:edges.len(),
            boundary_edges,non_manifold_edges,inconsistent_winding_edges,invalid_faces}
    }
    pub fn bounds(&self)->Result<Aabb,GeometryError> { Aabb::from_points(&self.vertices) }
    pub fn surface_area(&self)->Result<f64,GeometryError> {
        let mut sum=0.0;
        for tri in &self.triangles { sum+=self.triangle(*tri)?.area(); }
        if sum.is_finite(){Ok(sum)}else{Err(GeometryError::NonFiniteValue)}
    }
    pub fn signed_volume(&self)->Result<f64,GeometryError> {
        let mut sum=0.0;
        for tri in &self.triangles {
            let t=self.triangle(*tri)?;
            sum+=t.a.x*(t.b.y*t.c.z-t.b.z*t.c.y)
                +t.a.y*(t.b.z*t.c.x-t.b.x*t.c.z)
                +t.a.z*(t.b.x*t.c.y-t.b.y*t.c.x);
        }
        let volume=sum/6.0;
        if volume.is_finite(){Ok(volume)}else{Err(GeometryError::NonFiniteValue)}
    }
    pub fn transform(&mut self,transform:Transform3,tolerance:Tolerance)->Result<(),GeometryError> {
        transform.validate(tolerance)?;
        let transformed:Vec<_>=self.vertices.iter().map(|p|transform.transform_point(*p)).collect();
        if transformed.iter().any(|p|!p.is_finite()){return Err(GeometryError::NonFiniteValue);}
        self.vertices=transformed;
        if transform.linear_determinant()<0.0 {
            for tri in &mut self.triangles { tri.swap(1,2); }
        }
        Ok(())
    }
    pub fn triangle(&self,indices:[u32;3])->Result<Triangle3,GeometryError> {
        let get=|i:u32|self.vertices.get(i as usize).copied().ok_or(GeometryError::InvalidMesh);
        Ok(Triangle3{a:get(indices[0])?,b:get(indices[1])?,c:get(indices[2])?})
    }
    pub fn merge(&mut self,other:&Mesh)->Result<(),GeometryError> {
        if other.vertices.iter().any(|p|!p.is_finite()){return Err(GeometryError::NonFiniteValue);}
        let offset=u32::try_from(self.vertices.len()).map_err(|_|GeometryError::InvalidMesh)?;
        let mut faces=Vec::with_capacity(other.triangles.len());
        for tri in &other.triangles {
            let mut shifted=[0;3];
            for (slot,index) in shifted.iter_mut().zip(tri) {
                if *index as usize>=other.vertices.len(){return Err(GeometryError::InvalidMesh);}
                *slot=index.checked_add(offset).ok_or(GeometryError::InvalidMesh)?;
            }
            faces.push(shifted);
        }
        self.vertices.extend_from_slice(&other.vertices);
        self.triangles.extend(faces);
        Ok(())
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TopologyReport {
    pub vertex_count:usize,pub face_count:usize,pub edge_count:usize,
    pub boundary_edges:usize,pub non_manifold_edges:usize,
    pub inconsistent_winding_edges:usize,pub invalid_faces:usize,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IssueSeverity { Warning, Error }
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidationIssue { pub severity:IssueSeverity,pub code:String,pub message:String }
impl ValidationIssue {
    fn error(code:&str,message:impl Into<String>)->Self { Self{severity:IssueSeverity::Error,code:code.into(),message:message.into()} }
    fn warning(code:&str,message:impl Into<String>)->Self { Self{severity:IssueSeverity::Warning,code:code.into(),message:message.into()} }
}
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ValidationReport { pub issues:Vec<ValidationIssue> }
impl ValidationReport {
    pub fn is_valid(&self)->bool { !self.issues.iter().any(|i|i.severity==IssueSeverity::Error) }
    pub fn has_warnings(&self)->bool { self.issues.iter().any(|i|i.severity==IssueSeverity::Warning) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tetrahedron()->Mesh {
        Mesh::new(vec![Point3{x:0.0,y:0.0,z:0.0},Point3{x:1.0,y:0.0,z:0.0},
            Point3{x:0.0,y:1.0,z:0.0},Point3{x:0.0,y:0.0,z:1.0}],
            vec![[0,2,1],[0,1,3],[0,3,2],[1,2,3]])
    }
    #[test] fn rejects_negative_tolerance() {
        assert_eq!(Tolerance{absolute:-1.0,relative:0.0}.validate(),Err(GeometryError::InvalidTolerance));
    }
    #[test] fn unit_conversion_is_explicit_and_correct() {
        assert_eq!(LinearUnit::convert_value(1000.0,LinearUnit::Millimeter,LinearUnit::Meter).unwrap(),1.0);
        assert!((LinearUnit::convert_value(1.0,LinearUnit::Foot,LinearUnit::Inch).unwrap()-12.0).abs()<1.0e-12);
    }
    #[test] fn aabb_bounds_and_intersection() {
        let a=Aabb::from_points(&[Point3{x:-1.0,y:2.0,z:0.0},Point3{x:3.0,y:4.0,z:5.0}]).unwrap();
        assert_eq!(a.extent(),Vector3{x:4.0,y:2.0,z:5.0});
        let b=Aabb{min:Point3{x:2.0,y:3.0,z:4.0},max:Point3{x:4.0,y:5.0,z:6.0}};
        assert!(a.intersects(b,Tolerance::default()));
    }
    #[test] fn affine_transform_moves_points_and_rejects_singular_matrix() {
        let mut mesh=Mesh::new(vec![Point3::ORIGIN],vec![]);
        let mut t=Transform3::default();t.matrix[0][3]=2.0;t.matrix[1][3] = -1.0;
        mesh.transform(t,Tolerance::default()).unwrap();
        assert_eq!(mesh.vertices[0],Point3{x:2.0,y:-1.0,z:0.0});
        let mut singular=Transform3::default();singular.matrix[2][2]=0.0;
        assert_eq!(mesh.transform(singular,Tolerance::default()),Err(GeometryError::SingularTransform));
    }
    #[test] fn tetrahedron_is_closed_and_has_expected_volume() {
        let mesh=tetrahedron();
        assert!(mesh.validate(Tolerance::default()).is_valid());
        let topology=mesh.topology();
        assert_eq!(topology.boundary_edges,0);
        assert_eq!(topology.non_manifold_edges,0);
        assert!((mesh.signed_volume().unwrap()-1.0/6.0).abs()<1e-12);
    }
    #[test] fn open_mesh_reports_boundary_edges() {
        let mesh=Mesh::new(vec![Point3::ORIGIN,Point3{x:1.0,y:0.0,z:0.0},Point3{x:0.0,y:1.0,z:0.0}],vec![[0,1,2]]);
        assert_eq!(mesh.topology().boundary_edges,3);
        assert!(mesh.validate(Tolerance::default()).has_warnings());
    }
    #[test] fn detects_out_of_range_indices() {
        let mesh=Mesh::new(vec![Point3::ORIGIN],vec![[0,1,2]]);
        assert!(mesh.validate(Tolerance::default()).issues.iter().any(|i|i.code=="index_out_of_bounds"));
    }
    #[test] fn reflection_preserves_outward_orientation_by_reversing_winding() {
        let mut mesh=tetrahedron();
        let before=mesh.signed_volume().unwrap();
        let mut reflection=Transform3::default();reflection.matrix[0][0] = -1.0;
        mesh.transform(reflection,Tolerance::default()).unwrap();
        assert!((mesh.signed_volume().unwrap()-before).abs()<1e-12);
    }
    #[test] fn merge_offsets_indices_without_mutating_source() {
        let a=Mesh::new(vec![Point3::ORIGIN,Point3{x:1.0,y:0.0,z:0.0},Point3{x:0.0,y:1.0,z:0.0}],vec![[0,1,2]]);
        let b=a.clone();let mut merged=a.clone();merged.merge(&b).unwrap();
        assert_eq!(merged.vertices.len(),6);assert_eq!(merged.triangles[1],[3,4,5]);assert_eq!(b.triangles.len(),1);
    }
    #[test] fn conversion_provenance_requires_frames_units_and_tool() {
        let record=ConversionRecord{spec:ConversionSpec{from:RepresentationKind::Mesh,to:RepresentationKind::PointCloud,
            tolerance:Some(Tolerance::default()),approximation:Approximation::Bounded,
            preserves_topology:false,preserves_parameters:false},source_revision:1,output_revision:2,
            source_frame:"world".into(),target_frame:"world".into(),source_units:"m".into(),target_units:"m".into(),
            information_loss:vec!["surface connectivity".into()],tool:"mesh-sampler".into()};
        assert!(record.validate().is_ok());
    }
    #[test] fn conversion_rejects_exact_claim_with_tolerance() {
        let spec=ConversionSpec{from:RepresentationKind::Mesh,to:RepresentationKind::PointCloud,
            tolerance:Some(Tolerance::default()),approximation:Approximation::Exact,
            preserves_topology:false,preserves_parameters:false};
        assert_eq!(spec.validate(),Err(GeometryError::ExactConversionCannotDeclareApproximationTolerance));
    }
    #[test] fn transform_rejects_projective_matrix() {
        let mut t=Transform3::default();t.matrix[3][0]=1.0;
        assert_eq!(t.validate(Tolerance::default()),Err(GeometryError::InvalidInput));
    }
    #[test] fn degenerate_triangle_is_reported() {
        let mesh=Mesh::new(vec![Point3::ORIGIN,Point3{x:1.0,y:0.0,z:0.0},Point3{x:2.0,y:0.0,z:0.0}],vec![[0,1,2]]);
        assert!(mesh.validate(Tolerance::default()).issues.iter().any(|i|i.code=="degenerate_triangle"));
    }
}
