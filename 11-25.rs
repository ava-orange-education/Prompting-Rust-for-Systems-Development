fn process_file(path: &str) -> Result<ProcessedData, Error> {
    let contents = fs::read_to_string(path)?;
    let lines: Vec<&str> = contents.lines().collect();
    process_lines(&lines)
}
