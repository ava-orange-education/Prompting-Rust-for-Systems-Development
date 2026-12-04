let processed: Vec<_> = data.iter()
    .filter(|x| x.is_valid())
    .collect();

let transformed: Vec<_> = processed.iter()
    .map(|x| x.transform())
    .collect();

let filtered: Vec<_> = transformed.iter()
    .filter(|x| x.meets_criteria())
    .collect();
