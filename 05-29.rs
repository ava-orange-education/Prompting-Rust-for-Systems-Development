use std::collections::HashMap;
use std::hash::Hash;
use std::marker::PhantomData;

struct Unconfigured;
struct Configured;

struct ResultCache<K, V, State = Unconfigured> {
    cache: HashMap<K, V>,
    max_size: Option<usize>,
    hits: usize,
    misses: usize,
    evictions: usize,
    _state: PhantomData<State>,
}

#[derive(Debug)]
pub enum CacheError {
    ComputationFailed(String),
}

impl<K, V> ResultCache<K, V, Unconfigured> {
    pub fn new() -> Self {
        ResultCache {
            cache: HashMap::new(),
            max_size: None,
            hits: 0,
            misses: 0,
            evictions: 0,
            _state: PhantomData,
        }
    }

    pub fn with_max_size(mut self, size: usize) -> ResultCache<K, V, Configured> {
        ResultCache {
            cache: self.cache,
            max_size: Some(size),
            hits: self.hits,
            misses: self.misses,
            evictions: self.evictions,
            _state: PhantomData,
        }
    }
}

impl<K, V> ResultCache<K, V, Configured>
where
    K: Hash + Eq + Clone,
    V: Clone,
{
    pub fn get_or_compute<F>(&mut self, key: K, compute: F) -> Result<V, CacheError>
    where
        F: FnOnce(&K) -> Result<V, CacheError>,
    {
        if let Some(cached) = self.cache.get(&key) {
            self.hits += 1;
            return Ok(cached.clone());
        }

        self.misses += 1;
        let value = compute(&key)?;

        // Evict oldest entry if at capacity
        if let Some(max_size) = self.max_size {
            if self.cache.len() >= max_size {
                if let Some(first_key) = self.cache.keys().next().cloned() {
                    self.cache.remove(&first_key);
                    self.evictions += 1;
                }
            }
        }

        self.cache.insert(key.clone(), value.clone());
        Ok(value)
    }

    pub fn stats(&self) -> CacheStats {
        CacheStats {
            hits: self.hits,
            misses: self.misses,
            evictions: self.evictions,
            size: self.cache.len(),
        }
    }
}

#[derive(Debug)]
pub struct CacheStats {
    pub hits: usize,
    pub misses: usize,
    pub evictions: usize,
    pub size: usize,
}
