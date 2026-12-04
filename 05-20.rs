struct ResponseCache<V> {
    cache: HashMap<String, V>,
}

impl<V: Clone> ResponseCache<V> {
    fn get_or_fetch(&mut self, url: &str, fetch: impl FnOnce() -> V) -> V {
        if let Some(cached) = self.cache.get(url) {
            return cached.clone();
        }

        let value = fetch();
        self.cache.insert(url.to_string(), value.clone());
        value
    }
}
