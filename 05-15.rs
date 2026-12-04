use std::collections::HashMap;
use std::hash::Hash;

fn cached_compute<K, V, F>(
    cache: &mut HashMap<K, V>,
    key: K,
    compute: F,
) -> V
where
    K: Hash + Eq + Clone,
    V: Clone,
    F: FnOnce(&K) -> V,
{
    if let Some(cached) = cache.get(&key).cloned() {
        return cached;
    }

    let value = compute(&key);
    cache.insert(key.clone(), value.clone());
    value
}
