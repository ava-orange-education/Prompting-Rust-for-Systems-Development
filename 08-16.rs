fn parse_manifest(path: &Path) -> Result<Manifest> {
    let content = fs::read_to_string(path)
        .map_err(|source| DepsError::ManifestRead {
            path: path.to_path_buf(),
            source,
        })?;

    let manifest: Manifest = toml::from_str(&content)
        .map_err(|source| DepsError::ManifestParse {
            path: path.to_path_buf(),
            source,
        })?;

    Ok(manifest)
}
