pub fn analyze_dependencies(manifest_path: &Path, config: &Config)
    -> Result<DependencyGraph, AnalysisError>
{
    let manifest_content = std::fs::read_to_string(manifest_path)
        .map_err(|e| AnalysisError::ReadError(e))?;

    let manifest: Manifest = toml::from_str(&manifest_content)
        .map_err(|e| AnalysisError::ParseError(e))?;

    let mut graph = DependencyGraph::new();
    graph.set_root(manifest.package.name.clone());

    for (name, dep) in manifest.dependencies.iter() {
        if should_include(name, &config.include_filters) {
            graph.add_dependency(name.clone(), dep.version.clone());

            if let Some(max_depth) = config.max_depth {
                if graph.depth_of(name) > max_depth {
                    continue;
                }
            }

            // Recursively analyze dependencies
            if let Some(dep_manifest_path) = find_dependency_manifest(name) {
                let sub_graph = analyze_dependencies(&dep_manifest_path, config)?;
                graph.merge(sub_graph);
            }
        }
    }

    Ok(graph)
}
