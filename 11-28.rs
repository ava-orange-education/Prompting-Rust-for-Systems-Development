// Allocating approach
let json = serde_json::to_string(&data)?;
writer.write_all(json.as_bytes())?;

// Zero-copy approach
serde_json::to_writer(writer, &data)?;
