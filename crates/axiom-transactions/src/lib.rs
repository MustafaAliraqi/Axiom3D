//! Snapshot-based, revision-checked scene transaction boundary.
use axiom_scene_model::Scene;

#[derive(Clone, Debug, PartialEq)]
pub struct SceneTransaction { base_revision: u64, working: Scene }
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TransactionError {
    RevisionConflict { expected: u64, actual: u64 }, InvalidScene, RevisionOverflow,
}
impl SceneTransaction {
    pub fn begin(scene: &Scene) -> Self { Self { base_revision: scene.revision, working: scene.clone() } }
    pub fn scene(&self) -> &Scene { &self.working }
    pub fn scene_mut(&mut self) -> &mut Scene { &mut self.working }
    pub fn commit(self, target: &mut Scene) -> Result<u64, TransactionError> {
        if target.revision != self.base_revision {
            return Err(TransactionError::RevisionConflict { expected: self.base_revision, actual: target.revision });
        }
        self.working.validate().map_err(|_| TransactionError::InvalidScene)?;
        let revision = self.base_revision.checked_add(1).ok_or(TransactionError::RevisionOverflow)?;
        target.nodes = self.working.nodes;
        target.relations = self.working.relations;
        target.constraints = self.working.constraints;
        target.schema_version = self.working.schema_version;
        target.revision = revision;
        Ok(revision)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commit_increments_revision() {
        let mut scene = Scene::default(); let tx = SceneTransaction::begin(&scene);
        assert_eq!(tx.commit(&mut scene), Ok(1)); assert_eq!(scene.revision, 1);
    }
    #[test]
    fn rejects_stale_transaction() {
        let mut scene = Scene::default(); let first = SceneTransaction::begin(&scene);
        let second = SceneTransaction::begin(&scene); first.commit(&mut scene).unwrap();
        assert_eq!(second.commit(&mut scene),
            Err(TransactionError::RevisionConflict { expected: 0, actual: 1 }));
    }
}
