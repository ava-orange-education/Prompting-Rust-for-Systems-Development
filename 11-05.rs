pub struct ItemStore {
    items: Vec<String>,
}

impl ItemStore {
    pub fn contains(&self, item: &str) -> bool {
        self.items.iter().any(|i| i == item)
    }
}
