#[derive(Builder)]
struct Config {
    host: String,
    port: u16,
    debug: bool,
}
