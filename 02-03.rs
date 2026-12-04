fn count_matches(path: &Path, needle: &str) -> Result<usize, io::Error> {
    let contents = fs::read_to_string(path)?;
    let lines: Vec<String> = contents.lines().map(|l| l.to_string()).collect();
    Ok(lines.iter().filter(|l| l.contains(needle)).count())
}
