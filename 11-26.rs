use memmap2::Mmap;

fn process_file(path: &str) -> Result<ProcessedData, Error> {
    let file = File::open(path)?;
    let mmap = unsafe { Mmap::map(&file)? };
    let contents = std::str::from_utf8(&mmap)?;
    process_lines(contents.lines())
}
