fn expensive_computation(key: &String) -> Result<i32, CacheError> {
    // Simulate expensive work
    std::thread::sleep(std::time::Duration::from_millis(100));
    Ok(key.len() as i32 * 42)
}

fn main() -> Result<(), CacheError> {
    let mut cache = ResultCache::new()
        .with_max_size(100);

    let result1 = cache.get_or_compute("hello".to_string(), expensive_computation)?;
    println!("Result: {}", result1);

    let result2 = cache.get_or_compute("hello".to_string(), expensive_computation)?;
    println!("Result: {} (cached)", result2);

    let stats = cache.stats();
    println!("Cache stats: {:?}", stats);

    Ok(())
}
