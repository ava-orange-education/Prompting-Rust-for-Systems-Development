use proptest::prelude::*;

proptest! {
    #[test]
    fn normalize_is_idempotent(path in "(/[a-zA-Z0-9_-]+)+") {
        let normalized_once = normalize_path(&path);
        let normalized_twice = normalize_path(&normalized_once);
        prop_assert_eq!(normalized_once, normalized_twice);
    }

    #[test]
    fn normalize_handles_current_dir(
        components in prop::collection::vec("[a-zA-Z0-9_-]+", 1..10)
    ) {
        let path = components.join("/./");
        let normalized = normalize_path(&path);
        let expected = components.join("/");
        prop_assert_eq!(normalized, expected);
    }

    #[test]
    fn normalize_resolves_parent_dir(
        prefix in prop::collection::vec("[a-zA-Z0-9_-]+", 2..10),
        suffix in prop::collection::vec("[a-zA-Z0-9_-]+", 0..5)
    ) {
        let mut components = prefix.clone();
        components.push("..".to_string());
        components.extend(suffix);
        let path = components.join("/");
        let normalized = normalize_path(&path);

        let mut expected_components = prefix;
        expected_components.pop();
        expected_components.extend(suffix);
        let expected = expected_components.join("/");

        prop_assert_eq!(normalized, expected);
    }
}
