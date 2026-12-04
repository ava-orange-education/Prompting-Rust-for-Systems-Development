#[cfg(test)]
mod integration {
    use super::*;
    use tempfile::TempDir;
    use std::fs;

    fn create_test_project(name: &str, deps: &[(&str, &str)]) -> TempDir {
        let dir = TempDir::new().unwrap();
        let mut toml = format!(
            "[package]\nname = \"{}\"\nversion = \"0.1.0\"\n\n[dependencies]\n",
            name
        );

        for (dep_name, dep_version) in deps {
            toml.push_str(&format!("{} = \"{}\"\n", dep_name, dep_version));
        }

        fs::write(dir.path().join("Cargo.toml"), toml).unwrap();
        dir
    }

    #[test]
    fn test_analyze_single_crate() {
        let project = create_test_project("test", &[("serde", "1.0")]);
        let graph = build_graph(project.path()).unwrap();

        assert_eq!(graph.nodes.len(), 1);
        assert_eq!(graph.nodes.values().next().unwrap().id.name, "test");
    }

    #[test]
    fn test_workspace_analysis() {
        let workspace = TempDir::new().unwrap();

        fs::write(
            workspace.path().join("Cargo.toml"),
            "[workspace]\nmembers = [\"member-a\", \"member-b\"]\n"
        ).unwrap();

        let member_a = workspace.path().join("member-a");
        fs::create_dir(&member_a).unwrap();
        fs::write(
            member_a.join("Cargo.toml"),
            "[package]\nname = \"member-a\"\nversion = \"0.1.0\"\n"
        ).unwrap();

        let graph = build_graph(workspace.path()).unwrap();
        assert_eq!(graph.nodes.len(), 2);
    }
}
