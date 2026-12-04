pub trait DependencyResolver {
    fn resolve(&self, name: &str) -> Result<Option<Manifest>, AnalysisError>;
}
