let result: Vec<_> = data.iter()
    .filter(|x| x.is_valid())
    .map(|x| x.transform())
    .filter(|x| x.meets_criteria())
    .collect();
