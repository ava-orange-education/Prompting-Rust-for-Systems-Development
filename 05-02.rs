pub struct Raw;
pub struct Validated;

pub struct Config<S> {
    database_url: String,
    port: u16,
    pool_size: usize,
    _state: PhantomData<S>,
}

impl Config<Raw> {
    pub fn from_toml(path: &Path) -> Result<Self, ConfigError> { /* ... */ }

    pub fn with_env_overrides(self) -> Self { /* ... */ }

    pub fn validate(self) -> Result<Config<Validated>, ConfigError> { /* ... */ }
}

impl Config<Validated> {
    pub fn database_url(&self) -> &str { &self.database_url }
    pub fn port(&self) -> u16 { self.port }
}
