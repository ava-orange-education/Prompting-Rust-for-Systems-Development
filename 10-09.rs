fn should_analyze(
    name: &str,
    current_depth: usize,
    config: &AnalysisConfig,
) -> bool {
    if !config.include_filters.is_empty() {
        if !config.include_filters.iter().any(|filter| name.contains(filter)) {
            return false;
        }
    }

    if let Some(max_depth) = config.max_depth {
        if current_depth > max_depth {
            return false;
        }
    }

    true
}
