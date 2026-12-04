pub fn collect_unique<I, T>(iter: I) -> Vec<T>
where
    I: Iterator<Item = T>,
    T: Eq + Hash + Clone,
{
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for item in iter {
        if seen.insert(item.clone()) {
            result.push(item);
        }
    }
    result
}
