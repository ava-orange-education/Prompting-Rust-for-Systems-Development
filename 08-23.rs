use serde::Serialize;
use serde_json;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct JsonOutput {
    schema_version: u32,
    crates: Vec<JsonCrate>,
    dependencies: Vec<JsonDependency>,
    conflicts: Vec<JsonConflict>,
}

#[derive(Serialize)]
struct JsonCrate {
    name: String,
    version: Option<String>,
    source: String,
}

#[derive(Serialize)]
struct JsonDependency {
    from: String,
    to: String,
    kind: String,
    features: Vec<String>,
}

#[derive(Serialize)]
struct JsonConflict {
    crate_name: String,
    versions: Vec<String>,
    reason: String,
}

fn format_json(graph: &DependencyGraph) -> Result<String> {
    let output = build_json_output(graph);
    serde_json::to_string_pretty(&output)
        .map_err(|e| DepsError::FormatError { message: e.to_string() })
}
