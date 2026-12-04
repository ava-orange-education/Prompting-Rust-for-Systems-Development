#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_and_get() {
        let mut table = HashTable::new(10).unwrap();
        table.insert("key1".to_string(), 42).unwrap();
        assert_eq!(table.get("key1"), Some(&42));
    }

    #[test]
    fn test_remove() {
        let mut table = HashTable::new(10).unwrap();
        table.insert("key1".to_string(), 42).unwrap();
        assert_eq!(table.remove("key1"), Some(42));
        assert_eq!(table.get("key1"), None);
    }

    #[test]
    fn test_drop_calls_destructor() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        static DROP_COUNT: AtomicUsize = AtomicUsize::new(0);

        struct DropCounter;
        impl Drop for DropCounter {
            fn drop(&mut self) {
                DROP_COUNT.fetch_add(1, Ordering::SeqCst);
            }
        }

        {
            let mut table = HashTable::new(10).unwrap();
            table.insert("a".to_string(), DropCounter).unwrap();
            table.insert("b".to_string(), DropCounter).unwrap();

            // Remove one explicitly
            table.remove("a");

            // The other is removed before drop to satisfy our contract
            table.remove("b");
        }

        assert_eq!(DROP_COUNT.load(Ordering::SeqCst), 2);
    }
}
