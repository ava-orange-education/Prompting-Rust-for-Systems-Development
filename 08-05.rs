#[derive(Subcommand)]
enum Commands {
    Analyze {
        #[arg(long, short = 'p', default_value = ".")]
        path: PathBuf,

        #[arg(long, short = 'w')]
        workspace: bool,
    },
    Conflicts {
        #[arg(long, short = 'p', default_value = ".")]
        path: PathBuf,

        #[arg(long, default_value = "all")]
        severity: ConflictSeverity,
    },
    Tree {
        #[arg(long, short = 'p', default_value = ".")]
        path: PathBuf,

        #[arg(long, short = 'd')]
        max_depth: Option<usize>,
    },
}

#[derive(ValueEnum, Clone)]
enum ConflictSeverity {
    All,
    Major,
    Minor,
}
