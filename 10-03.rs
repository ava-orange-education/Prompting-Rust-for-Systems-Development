pub trait AnalysisResult {
    fn dependencies(&self) -> Box<dyn Iterator<Item = &Dependency> + '_>;
    fn root_package(&self) -> &Package;
    fn dependency_count(&self) -> usize;
    fn has_cycles(&self) -> bool;
}
