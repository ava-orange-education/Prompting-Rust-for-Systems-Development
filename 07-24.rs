impl<PortState> ServerConfigBuilder<Unset, PortState> {
    fn host(self, value: String) -> ServerConfigBuilder<Set, PortState> {
        ServerConfigBuilder {
            host: Some(value),
            port: self.port,
            timeout_ms: self.timeout_ms,
            _phantom: std::marker::PhantomData,
        }
    }
}
