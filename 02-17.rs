pub fn check_and_consume(&self, client_id: &str) -> Result<(), RateLimitError> {
    let mut buckets = self.buckets.lock().map_err(|e| RateLimitError::PoisonError(e.to_string()))?;
    let bucket = buckets
        .entry(client_id.to_string())
        .or_insert_with(|| TokenBucket::new(self.capacity, self.refill_rate));

    if bucket.try_consume() {
        Ok(())
    } else {
        Err(RateLimitError::Limited)
    }
}

#[derive(Debug)]
pub enum RateLimitError {
    Limited,
    PoisonError(String),
}

impl std::fmt::Display for RateLimitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RateLimitError::Limited => write!(f, "Rate limit exceeded"),
            RateLimitError::PoisonError(e) => write!(f, "Lock poison error: {}", e),
        }
    }
}
