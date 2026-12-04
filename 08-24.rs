#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_manifest() {
        let toml = r#"
            [package]
            name = "test-crate"
            version = "0.1.0"

            [dependencies]
            serde = "1.0"
        "#;

        let manifest: Manifest = toml::from_str(toml).unwrap();
        assert_eq!(manifest.package.unwrap().name, "test-crate");
        assert_eq!(manifest.dependencies.len(), 1);
    }

    #[test]
    fn test_parse_workspace_manifest() {
        let toml = r#"
            [workspace]
            members = ["crate-a", "crate-b"]
        "#;

        let manifest: Manifest = toml::from_str(toml).unwrap();
        assert!(manifest.package.is_none());
        assert_eq!(manifest.workspace.unwrap().members.len(), 2);
    }
}
