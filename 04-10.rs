fn process_all(items: &Vec<Item>) {
    for item in items {
        process_item(item.clone());
    }
}

fn process_item(item: Item) {
    // ... processing that consumes item
}
