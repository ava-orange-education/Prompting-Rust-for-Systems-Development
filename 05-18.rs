struct ResponseCache {
    cache: HashMap<String, String>,
}

impl ResponseCache {
    fn get_or_fetch(&mut self, url: &str, fetch: impl FnOnce() -> String) -> String {
        if let Some(cached) = self.cache.get(url) {
            return cached.clone();
        }

        let body = fetch();
        self.cache.insert(url.to_string(), body.clone());
        body
    }
}
