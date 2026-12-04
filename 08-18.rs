use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
struct NodeId {
    name: String,
    version: Option<String>,
    source: DependencySource,
}

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
enum DependencySource {
    CratesIo,
    Path(PathBuf),
    Git(String),
}

#[derive(Debug)]
struct DependencyGraph {
    nodes: HashMap<NodeId, Node>,
    edges: HashMap<NodeId, Vec<Edge>>,
}

#[derive(Debug)]
struct Node {
    id: NodeId,
    manifest: Manifest,
}

#[derive(Debug)]
struct Edge {
    target: NodeId,
    kind: DependencyKind,
    features: Vec<String>,
}

#[derive(Debug, Clone, Copy)]
enum DependencyKind {
    Normal,
    Dev,
    Build,
}

impl DependencyGraph {
    fn new() -> Self {
        DependencyGraph {
            nodes: HashMap::new(),
            edges: HashMap::new(),
        }
    }

    fn add_node(&mut self, id: NodeId, manifest: Manifest) {
        self.nodes.insert(id.clone(), Node { id, manifest });
    }

    fn add_edge(&mut self, from: NodeId, to: NodeId, kind: DependencyKind, features: Vec<String>) {
        self.edges.entry(from).or_insert_with(Vec::new).push(Edge {
            target: to,
            kind,
            features,
        });
    }

    fn find_dependents(&self, target: &NodeId) -> Vec<&NodeId> {
        self.edges
            .iter()
            .filter(|(_, edges)| edges.iter().any(|e| &e.target == target))
            .map(|(id, _)| id)
            .collect()
    }

    fn find_dependencies(&self, source: &NodeId) -> Option<&Vec<Edge>> {
        self.edges.get(source)
    }
}
