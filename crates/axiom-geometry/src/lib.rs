//! Geometry-neutral contracts; concrete kernels live in specialized backends.
use axiom_scene_model::RepresentationKind;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tolerance { pub absolute: f64, pub relative: f64 }
impl Tolerance {
    pub fn validate(self) -> Result<(), GeometryError> {
        if !self.absolute.is_finite() || !self.relative.is_finite()
            || self.absolute < 0.0 || self.relative < 0.0 {
            return Err(GeometryError::InvalidTolerance);
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Approximation { Exact, Bounded, Heuristic, Lossy, Unknown }
#[derive(Clone, Debug, PartialEq)]
pub struct ConversionSpec {
    pub from: RepresentationKind, pub to: RepresentationKind,
    pub tolerance: Option<Tolerance>, pub approximation: Approximation,
    pub preserves_topology: bool, pub preserves_parameters: bool,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GeometryError { InvalidTolerance, UnsupportedConversion, MissingKernel, InvalidInput }
pub trait GeometryKernel {
    fn name(&self) -> &'static str;
    fn supports(&self, kind: &RepresentationKind) -> bool;
    fn can_convert(&self, from: &RepresentationKind, to: &RepresentationKind) -> bool;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_negative_tolerance() {
        assert_eq!(Tolerance { absolute: -1.0, relative: 0.0 }.validate(),
            Err(GeometryError::InvalidTolerance));
    }
}
