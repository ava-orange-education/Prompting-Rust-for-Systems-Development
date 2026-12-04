impl ConfigLoader {
    const MAX_CONFIG_SIZE: u64 = 1024 * 1024; // 1MB limit

    pub fn load(&self, path: &Path) -> Result<Config, ConfigError> {
        // Validate path to prevent directory traversal
        let canonical = path.canonicalize()
            .map_err(|e| ConfigError::IoError { source: e })?;

        if !self.is_allowed_path(&canonical) {
            return Err(ConfigError::InvalidPath);
        }

        // Check file size before reading
        let metadata = fs::metadata(&canonical)
            .map_err(|e| ConfigError::IoError { source: e })?;

        if metadata.len() > Self::MAX_CONFIG_SIZE {
            return Err(ConfigError::FileTooLarge {
                size: metadata.len(),
                max: Self::MAX_CONFIG_SIZE,
            });
        }

        let content = fs::read_to_string(&canonical)
            .map_err(|e| ConfigError::IoError { source: e })?;

        let config: Config = toml::from_str(&content)
            .map_err(|e| ConfigError::ParseError {
                message: e.to_string(),
            })?;

        self.validate(&config)?;
        Ok(config)
    }

    fn is_allowed_path(&self, path: &Path) -> bool {
        // Implement policy for allowed configuration file locations
        // This prevents loading arbitrary files from the system
        path.starts_with(&self.config_dir)
    }
}
