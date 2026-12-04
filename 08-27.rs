use proptest::prelude::*;

proptest! {
    #[test]
    fn test_no_cycles_in_valid_graphs(
        nodes in prop::collection::vec(any::<String>(), 1..20)
    ) {
        let mut graph = DependencyGraph::new();

        for name in &nodes {
            let id = NodeId {
                name: name.clone(),
                version: Some("1.0.0".to_string()),
                source: DependencySource::CratesIo,
            };
            graph.add_node(id, create_minimal_manifest(name));
        }

        // Add random edges but avoid creating obvious cycles
        // Then verify cycle detection works correctly
    }
}
