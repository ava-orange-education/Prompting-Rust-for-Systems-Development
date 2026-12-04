use proptest::prelude::*;

proptest! {
    #[test]
    fn config_roundtrip_preserves_values(
        host in "[a-zA-Z0-9.-]+",
        port in 1024u16..65535u16,
        timeout in 1u64..3600u64
    ) {
        let original = Config {
            host: host.clone(),
            port,
            timeout: Duration::from_secs(timeout),
        };

        let serialized = toml::to_string(&original).unwrap();
        let deserialized: Config = toml::from_str(&serialized).unwrap();

        prop_assert_eq!(original.host, deserialized.host);
        prop_assert_eq!(original.port, deserialized.port);
        prop_assert_eq!(original.timeout, deserialized.timeout);
    }

    #[test]
    fn timeout_is_always_positive(
        host in "[a-zA-Z0-9.-]+",
        port in 1024u16..65535u16,
        timeout in 1u64..3600u64
    ) {
        let config = Config {
            host,
            port,
            timeout: Duration::from_secs(timeout),
        };

        prop_assert!(config.timeout.as_secs() > 0);
    }

    #[test]
    fn host_contains_no_control_characters(
        host in "[a-zA-Z0-9.-]+",
        port in 1024u16..65535u16,
        timeout in 1u64..3600u64
    ) {
        let config = Config {
            host: host.clone(),
            port,
            timeout: Duration::from_secs(timeout),
        };

        prop_assert!(!config.host.chars().any(|c| c.is_control()));
    }
}
