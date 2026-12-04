pub fn parse_records(input: &str) -> Vec<Record> {
    let mut records = Vec::with_capacity(input.lines().count());
    for line in input.lines() {
        let record = Record::parse(line);
        records.push(record);
    }
    records
}

impl Record {
    fn parse(line: &str) -> Self {
        let mut fields = line.split(',');
        Record {
            id: fields.next().unwrap().parse().unwrap(),
            name: fields.next().unwrap().to_string(),
            // ... parse other fields directly
        }
    }
}
