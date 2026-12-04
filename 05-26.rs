use std::borrow::Cow;

fn get_config_value(key: &str) -> Option<Cow<'static, str>> {
    match key {
        "database_url" => Some(Cow::Borrowed(DATABASE_URL)),
        "api_key" => Some(Cow::Owned(load_api_key())),
        _ => None,
    }
}
