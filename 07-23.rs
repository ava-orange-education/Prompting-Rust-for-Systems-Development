impl ServerConfig {
    fn builder() -> ServerConfigBuilder<Unset, Unset> {
        ServerConfigBuilder {
            host: None,
            port: None,
            timeout_ms: None,
            _phantom: std::marker::PhantomData,
        }
    }
}
