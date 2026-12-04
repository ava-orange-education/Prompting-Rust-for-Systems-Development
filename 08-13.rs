use glob::glob;
use std::path::PathBuf;

fn resolve_workspace_members(
    workspace_root: &Path,
    workspace: &Workspace,
) -> Result<Vec<(PathBuf, Manifest)>, Box<dyn std::error::Error>> {
    let mut members = Vec::new();

    for member_pattern in &workspace.members {
        let pattern_path = workspace_root.join(member_pattern).join("Cargo.toml");
        let pattern = pattern_path.to_string_lossy();

        for entry in glob(&pattern)? {
            let manifest_path = entry?;

            if should_exclude(&manifest_path, workspace_root, &workspace.exclude) {
                continue;
            }

            let manifest = parse_manifest(&manifest_path)?;
            members.push((manifest_path, manifest));
        }
    }

    Ok(members)
}

fn should_exclude(path: &Path, workspace_root: &Path, exclude: &[String]) -> bool {
    let relative = path.strip_prefix(workspace_root).unwrap_or(path);

    exclude.iter().any(|pattern| {
        let pattern_path = PathBuf::from(pattern);
        relative.starts_with(&pattern_path)
    })
}
