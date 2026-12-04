use anyhow::{Context, Result};

fn process_file(path: &str) -> Result<ProcessedData> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read input file '{}'", path))?;

    let data = parse_content(&content)
        .with_context(|| format!("Failed to parse content from '{}'", path))?;

    Ok(data)
}

fn fetch_remote_data(url: &str) -> Result<RemoteData> {
    let response = reqwest::blocking::get(url)
        .with_context(|| format!("Failed to fetch data from '{}'", url))?;

    let data = response.json()
        .context("Failed to parse JSON response")?;

    Ok(data)
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let input_file = args.get(1).context("Missing input file argument")?;
    let api_url = args.get(2).context("Missing API URL argument")?;

    let local_data = process_file(input_file)
        .context("Processing input file")?;

    let remote_data = fetch_remote_data(api_url)
        .context("Fetching remote data")?;

    combine_and_output(&local_data, &remote_data)
        .context("Writing output")?;

    Ok(())
}
