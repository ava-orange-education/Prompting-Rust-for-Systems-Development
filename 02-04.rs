fn count_matches(path: &Path, needle: &str) -> Result<usize, io::Error> {
    let reader = BufReader::new(File::open(path)?);
    let mut count = 0;
    for line in reader.lines() {
        if line?.contains(needle) {
            count += 1;
        }
    }
    Ok(count)
}
