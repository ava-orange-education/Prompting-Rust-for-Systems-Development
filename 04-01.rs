fn process_items(items: &mut Vec<String>) {
    for item in items.iter() {
        if item.len() > 10 {
            items.push(format!("long: {}", item));
        }
    }
}
