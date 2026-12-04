struct ServerConfigBuilder<HostState, PortState> {
    host: Option<String>,
    port: Option<u16>,
    timeout_ms: Option<u32>,
    _phantom: std::marker::PhantomData<(HostState, PortState)>,
}
