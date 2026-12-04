#[derive(Debug)]
pub struct TokenBucket {
    capacity: u32,
    tokens: f64,
    refill_rate: f64,
    last_refill: Instant,
}

// Implementation unchanged

pub fn check_and_consume(&self, client_id: &str) -> Result<(), RateLimitError> {
    let mut buckets = self.buckets.lock().map_err(|e| RateLimitError::PoisonError(e.to_string()))?;

    // Cleanup pass
    let now = Instant::now();
    buckets.retain(|_, bucket| {
        let idle_time = now.duration_since(bucket.last_refill);
        !(idle_time > self.max_idle_time && bucket.tokens >= self.capacity as f64)
    });

    // Use the entry API efficiently
    let bucket = buckets
        .entry(client_id.to_string())
        .or_insert_with(|| TokenBucket::new(self.capacity, self.refill_rate));

    if bucket.try_consume() {
        Ok(())
    } else {
        Err(RateLimitError::Limited)
    }
}
