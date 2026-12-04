struct Config<'a> {
    database_url: Cow<'a, str>,
    api_key: Cow<'a, str>,
    debug_mode: bool,
}
