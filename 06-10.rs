#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_pop_basic() {
        let mut buffer = CircularBuffer::new(3);
        assert_eq!(buffer.push(1), Ok(()));
        assert_eq!(buffer.push(2), Ok(()));
        assert_eq!(buffer.pop(), Some(1));
        assert_eq!(buffer.pop(), Some(2));
        assert_eq!(buffer.pop(), None);
    }

    #[test]
    fn test_wrapping() {
        let mut buffer = CircularBuffer::new(2);
        assert_eq!(buffer.push(1), Ok(()));
        assert_eq!(buffer.push(2), Ok(()));
        assert_eq!(buffer.pop(), Some(1));
        assert_eq!(buffer.push(3), Ok(()));
        assert_eq!(buffer.pop(), Some(2));
        assert_eq!(buffer.pop(), Some(3));
    }

    #[test]
    fn test_full_buffer() {
        let mut buffer = CircularBuffer::new(2);
        assert_eq!(buffer.push(1), Ok(()));
        assert_eq!(buffer.push(2), Ok(()));
        assert_eq!(buffer.push(3), Err(3));
    }

    #[test]
    fn test_drop_cleans_up() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        static DROP_COUNT: AtomicUsize = AtomicUsize::new(0);

        struct DropCounter;
        impl Drop for DropCounter {
            fn drop(&mut self) {
                DROP_COUNT.fetch_add(1, Ordering::SeqCst);
            }
        }

        {
            let mut buffer = CircularBuffer::new(3);
            buffer.push(DropCounter).unwrap();
            buffer.push(DropCounter).unwrap();
            buffer.pop(); // Drops one
            buffer.push(DropCounter).unwrap();
            // buffer drops with 2 elements remaining
        }

        assert_eq!(DROP_COUNT.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn test_multiple_cycles() {
        let mut buffer = CircularBuffer::new(2);
        for i in 0..100 {
            buffer.push(i).ok();
            if i % 2 == 0 {
                buffer.pop();
            }
        }
    }
}
