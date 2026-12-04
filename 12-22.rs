#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn create_temp_config(content: &str) -> NamedTempFile {
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(content.as_bytes()).unwrap();
        file
    }

    #[test]
    fn load_valid_config_succeeds() {
        let config_content = r#"
            host = "localhost"
            port = 8080
            timeout = 30
        "#;
        let file = create_temp_config(config_content);
        let loader = ConfigLoader::new();
        let config = loader.load(file.path()).unwrap();

        assert_eq!(config.host, "localhost");
        assert_eq!(config.port, 8080);
        assert_eq!(config.timeout, Duration::from_secs(30));
    }

    #[test]
    fn load_missing_required_field_returns_error() {
        let config_content = r#"
            port = 8080
        "#;
        let file = create_temp_config(config_content);
        let loader = ConfigLoader::new();
        let result = loader.load(file.path());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(),
            ConfigError::MissingField { field } if field == "host"));
    }

    #[test]
    fn load_applies_default_for_optional_fields() {
        let config_content = r#"
            host = "localhost"
            port = 8080
        "#;
        let file = create_temp_config(config_content);
        let loader = ConfigLoader::new();
        let config = loader.load(file.path()).unwrap();

        assert_eq!(config.timeout, Duration::from_secs(60)); // default value
    }

    #[test]
    fn load_validates_port_range() {
        let config_content = r#"
            host = "localhost"
            port = 70000
        "#;
        let file = create_temp_config(config_content);
        let loader = ConfigLoader::new();
        let result = loader.load(file.path());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(),
            ConfigError::ValidationFailed { .. }));
    }

    #[test]
    fn load_handles_invalid_toml_syntax() {
        let config_content = r#"
            host = localhost
            port = not_a_number
        "#;
        let file = create_temp_config(config_content);
        let loader = ConfigLoader::new();
        let result = loader.load(file.path());

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(),
            ConfigError::ParseError { .. }));
    }

    #[test]
    fn load_propagates_file_system_errors() {
        let loader = ConfigLoader::new();
        let result = loader.load(Path::new("/nonexistent/config.toml"));

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(),
            ConfigError::IoError { .. }));
    }
}
