pub struct AnalysisConfig {
    pub verbose: bool,
    pub max_depth: Option<usize>,
    pub include_filters: Vec<String>,
}

impl AnalysisConfig {
    pub fn from_config(config: &Config) -> Self {
        Self {
            verbose: config.verbose,
            max_depth: config.max_depth,
            include_filters: config.include_filters.clone(),
        }
    }
}
