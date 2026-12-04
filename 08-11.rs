#[derive(Debug, Deserialize)]
struct Manifest {
    package: Option<Package>,
    #[serde(default)]
    dependencies: HashMap<String, Dependency>,
    #[serde(default, rename = "dev-dependencies")]
    dev_dependencies: HashMap<String, Dependency>,
    #[serde(default, rename = "build-dependencies")]
    build_dependencies: HashMap<String, Dependency>,
    workspace: Option<Workspace>,
    #[serde(default)]
    target: HashMap<String, Target>,
}

#[derive(Debug, Deserialize)]
struct Workspace {
    members: Vec<String>,
    #[serde(default)]
    exclude: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Target {
    #[serde(default)]
    dependencies: HashMap<String, Dependency>,
}
