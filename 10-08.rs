fn load_manifest(path: &Path) -> Result<Manifest, AnalysisError> {
    let content = std::fs::read_to_string(path)
        .map_err(AnalysisError::ReadError)?;

    toml::from_str(&content)
        .map_err(AnalysisError::ParseError)
}
