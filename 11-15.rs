pub fn parse_records(input: &str) -> Vec<Record> {
    let mut records = Vec::new();
    for line in input.lines() {
        let fields: Vec<String> = line
            .split(',')
            .map(|s| s.to_string())
            .collect();
        let record = Record::from_fields(fields);
        records.push(record);
    }
    records
}
