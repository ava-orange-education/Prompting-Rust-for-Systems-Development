fn build(self) -> Result<Config, String> {
    Ok(Config {
        host: self.host.ok_or("host is required")?,
        port: self.port.unwrap_or(8080),
        debug: self.debug.ok_or("debug is required")?,
    })
}
