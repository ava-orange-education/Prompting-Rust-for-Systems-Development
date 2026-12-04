use colored::Colorize;

fn format_human(graph: &DependencyGraph, show_tree: bool) -> String {
    let mut output = String::new();

    let workspace_deps: Vec<_> = graph.nodes.values()
        .filter(|n| matches!(n.id.source, DependencySource::Path(_)))
        .collect();

    if !workspace_deps.is_empty() {
        output.push_str(&"Workspace Members:\n".bold().to_string());
        for node in workspace_deps {
            output.push_str(&format!("  {} {}\n",
                node.id.name.green(),
                node.id.version.as_deref().unwrap_or("*")
            ));

            if show_tree {
                if let Some(edges) = graph.find_dependencies(&node.id) {
                    for edge in edges {
                        output.push_str(&format!("    {} {}\n",
                            "→".dimmed(),
                            edge.target.name
                        ));
                    }
                }
            }
        }
        output.push('\n');
    }

    output
}
