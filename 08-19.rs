fn build_graph(project_path: &Path) -> Result<DependencyGraph> {
    let manifest_path = project_path.join("Cargo.toml");
    let manifest = parse_manifest(&manifest_path)?;

    let mut graph = DependencyGraph::new();

    if let Some(workspace) = &manifest.workspace {
        let members = resolve_workspace_members(project_path, workspace)?;

        for (member_path, member_manifest) in members {
            add_manifest_to_graph(&mut graph, &member_manifest, &member_path)?;
        }
    } else {
        add_manifest_to_graph(&mut graph, &manifest, &manifest_path)?;
    }

    Ok(graph)
}

fn add_manifest_to_graph(
    graph: &mut DependencyGraph,
    manifest: &Manifest,
    manifest_path: &Path,
) -> Result<()> {
    let package = manifest.package.as_ref()
        .ok_or_else(|| DepsError::WorkspaceConfig {
            path: manifest_path.to_path_buf(),
            message: "Manifest has no package section".to_string(),
        })?;

    let node_id = NodeId {
        name: package.name.clone(),
        version: Some(package.version.clone()),
        source: DependencySource::Path(manifest_path.parent().unwrap().to_path_buf()),
    };

    graph.add_node(node_id.clone(), manifest.clone());

    for (name, dep) in &manifest.dependencies {
        add_dependency_edge(graph, &node_id, name, dep, DependencyKind::Normal)?;
    }

    for (name, dep) in &manifest.dev_dependencies {
        add_dependency_edge(graph, &node_id, name, dep, DependencyKind::Dev)?;
    }

    for (name, dep) in &manifest.build_dependencies {
        add_dependency_edge(graph, &node_id, name, dep, DependencyKind::Build)?;
    }

    Ok(())
}
