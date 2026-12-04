#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_entries_maintains_sorted_order() {
        let entries = vec![
            Entry::new("a", 1),
            Entry::new("b", 2),
            Entry::new("c", 3),
        ];
        let result = process_entries(entries.clone()).unwrap();
        assert_eq!(result, entries);
    }

    #[test]
    fn process_entries_sorts_unsorted_input() {
        let entries = vec![
            Entry::new("c", 3),
            Entry::new("a", 1),
            Entry::new("b", 2),
        ];
        let expected = vec![
            Entry::new("a", 1),
            Entry::new("b", 2),
            Entry::new("c", 3),
        ];
        let result = process_entries(entries).unwrap();
        assert_eq!(result, expected);
    }

    #[test]
    fn process_entries_handles_empty_input() {
        let entries: Vec<Entry> = vec![];
        let result = process_entries(entries).unwrap();
        assert!(result.is_empty());
    }

    #[test]
    fn process_entries_returns_error_for_invalid_data() {
        let entries = vec![
            Entry::new("", 1),  // Empty name is invalid
        ];
        let result = process_entries(entries);
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), ProcessError::InvalidEntry));
    }
}
