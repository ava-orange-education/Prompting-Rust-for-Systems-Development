impl ServerConfigBuilder<Set, Set> {
    fn build(self) -> ServerConfig {
        ServerConfig {
            host: self.host.unwrap(),
            port: self.port.unwrap(),
            timeout_ms: self.timeout_ms,
        }
    }
}
