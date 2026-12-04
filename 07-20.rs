#[derive(Builder)]
struct ServerConfig {
    host: String,
    port: u16,
    #[builder(optional)]
    timeout_ms: Option<u32>,
}

let config = ServerConfig::builder()
    .host("localhost".to_string())
    .port(8080)
    .build(); // Compiles because host and port are set

let incomplete = ServerConfig::builder()
    .host("localhost".to_string())
    .build(); // Compile error: port not set
