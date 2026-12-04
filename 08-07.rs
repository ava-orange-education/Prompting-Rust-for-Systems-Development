#[derive(Subcommand)]
enum Commands {
    #[command(about = "Analyze all dependencies with detailed information")]
    #[command(long_about = "Provides comprehensive analysis of all dependencies \
                            including versions, features, and sources. Use this \
                            for general dependency audits.")]
    Analyze {
        // ...
    },

    #[command(about = "Show only version conflicts requiring attention")]
    #[command(long_about = "Filters dependency analysis to show only cases where \
                            different parts of your dependency tree require \
                            incompatible versions of the same crate.")]
    Conflicts {
        // ...
    },

    #[command(about = "Display dependency relationships as a tree")]
    #[command(long_about = "Visualizes the dependency graph showing which crates \
                            depend on which. Useful for understanding why a \
                            particular crate appears in your dependencies.")]
    Tree {
        // ...
    },
}
