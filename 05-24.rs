fn get_config_value(key: &str) -> Option<String> {
    match key {
        "database_url" => Some(DATABASE_URL.to_string()),
        "api_key" => Some(load_api_key()),
        _ => None,
    }
}
