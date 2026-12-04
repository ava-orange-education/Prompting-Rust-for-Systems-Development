#[derive(Builder)]
struct Config {
    host: String,
    #[builder(default = 8080)]
    port: u16,
    debug: bool,
}
