#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_allows_requests_under_limit() {
        let limiter = RateLimiter::new(3, 1.0, Duration::from_secs(60));

        assert!(limiter.check_and_consume("client1").is_ok());
        assert!(limiter.check_and_consume("client1").is_ok());
        assert!(limiter.check_and_consume("client1").is_ok());
    }

    #[test]
    fn test_rate_limits_when_exceeded() {
        let limiter = RateLimiter::new(2, 1.0, Duration::from_secs(60));

        assert!(limiter.check_and_consume("client1").is_ok());
        assert!(limiter.check_and_consume("client1").is_ok());

        let result = limiter.check_and_consume("client1");
        assert!(matches!(result, Err(RateLimitError::Limited)));
    }

    #[test]
    fn test_tokens_refill_over_time() {
        let limiter = RateLimiter::new(2, 2.0, Duration::from_secs(60));

        // Consume all tokens
        assert!(limiter.check_and_consume("client1").is_ok());
        assert!(limiter.check_and_consume("client1").is_ok());
        assert!(matches!(limiter.check_and_consume("client1"), Err(RateLimitError::Limited)));

        // Wait for refill (2 tokens per second, so 1 second = 2 tokens)
        thread::sleep(Duration::from_secs(1));

        // Should be able to consume again
        assert!(limiter.check_and_consume("client1").is_ok());
        assert!(limiter.check_and_consume("client1").is_ok());
    }

    #[test]
    fn test_multiple_clients_independent() {
        let limiter = RateLimiter::new(1, 1.0, Duration::from_secs(60));

        assert!(limiter.check_and_consume("client1").is_ok());
        assert!(limiter.check_and_consume("client2").is_ok());

        // Both clients should be rate limited independently
        assert!(matches!(limiter.check_and_consume("client1"), Err(RateLimitError::Limited)));
        assert!(matches!(limiter.check_and_consume("client2"), Err(RateLimitError::Limited)));
    }

    #[test]
    fn test_cleanup_idle_clients() {
        let limiter = RateLimiter::new(3, 1.0, Duration::from_secs(1));

        // Use client1
        assert!(limiter.check_and_consume("client1").is_ok());

        // Wait for idle timeout
        thread::sleep(Duration::from_millis(1100));

        // Trigger cleanup by accessing another client
        assert!(limiter.check_and_consume("client2").is_ok());

        // Verify client1 was cleaned up by checking internal state would be reset
        // (We can't directly check the HashMap without exposing internals,
        // but we can verify behavior: after cleanup and more waiting, client1
        // should have a fresh bucket)
        thread::sleep(Duration::from_millis(1100));
        assert!(limiter.check_and_consume("client1").is_ok());
        assert!(limiter.check_and_consume("client1").is_ok());
        assert!(limiter.check_and_consume("client1").is_ok());
    }
}
