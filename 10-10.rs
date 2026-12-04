impl DependencyGraph {
    pub fn from_manifest(
        manifest: Manifest,
        config: &AnalysisConfig,
        resolver: &dyn DependencyResolver,
    ) -> Result<Self, AnalysisError> {
        let mut graph = DependencyGraph::new();
        graph.set_root(manifest.package.name.clone());

        for (name, dep) in manifest.dependencies.iter() {
            if should_analyze(name, 0, config) {
                graph.add_dependency(name.clone(), dep.version.clone());

                if let Some(dep_manifest) = resolver.resolve(name)? {
                    let sub_graph = Self::from_manifest(
                        dep_manifest,
                        config,
                        resolver,
                    )?;
                    graph.merge(sub_graph);
                }
            }
        }

        Ok(graph)
    }
}
