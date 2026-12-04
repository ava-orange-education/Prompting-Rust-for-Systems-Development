struct Cache<K, V> {
    cache: HashMap<K, V>,
}

impl<K, V> Cache<K, V>
where
    K: Hash + Eq + Clone,
    V: Clone,
{
    fn get_or_compute(&mut self, key: K, compute: impl FnOnce(&K) -> V) -> V {
        if let Some(cached) = self.cache.get(&key) {
            return cached.clone();
        }

        let value = compute(&key);
        self.cache.insert(key.clone(), value.clone());
        value
    }
}
