use std::{collections::HashMap, hash::Hash};

/// Also known as a Bag or Counter.
/// Simple implementation backed by a native HashMap
pub struct MultiSet<T> {
    backing: HashMap<T, usize>,
}

impl<T> MultiSet<T>
where
    T: Eq + Hash,
{
    pub fn new() -> Self {
        Self {
            backing: HashMap::new(),
        }
    }

    pub fn add(&mut self, item: T) {
        self.backing
            .entry(item)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    pub fn count(&self, item: &T) -> usize {
        self.backing.get(item).copied().unwrap_or(0)
    }

    pub fn top_n(&self, n: usize) -> Vec<T>
    where
        T: Clone,
    {
        let mut items: Vec<(&T, &usize)> = self.backing.iter().collect();
        items.sort_by_key(|(_item, count)| *count);
        items
            .iter()
            .rev()
            .take(n)
            .cloned()
            .map(|(item, _count)| item.clone())
            .collect()
    }

    pub fn bottom_n(&self, n: usize) -> Vec<T>
    where
        T: Clone,
    {
        let mut items: Vec<(&T, &usize)> = self.backing.iter().collect();
        items.sort_by_key(|(_item, count)| *count);
        items
            .iter()
            .take(n)
            .cloned()
            .map(|(item, _count)| item.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create() {
        let _ms: MultiSet<String> = MultiSet::new();
    }

    #[test]
    fn add_unseen_item() {
        let mut ms: MultiSet<String> = MultiSet::new();
        ms.add(String::from("Unseen"));
    }

    #[test]
    fn add_seen_item() {
        let mut ms: MultiSet<String> = MultiSet::new();
        let item = String::from("Seen");
        ms.add(item.clone());
        ms.add(item);
    }

    #[test]
    fn basic_count() {
        let mut ms: MultiSet<String> = MultiSet::new();
        let item = String::from("Seen");
        ms.add(item.clone());
        assert_eq!(ms.count(&item), 1);
    }

    #[test]
    fn count_unseen() {
        let ms: MultiSet<String> = MultiSet::new();
        let item = String::from("Unseen");
        assert_eq!(ms.count(&item), 0);
    }

    #[test]
    fn top_bottom_n_basic() {
        let mut ms: MultiSet<String> = MultiSet::new();
        let item = String::from("Five");
        for _ in 0..5 {
            ms.add(item.clone());
        }
        ms.add(String::from("One"));

        assert_eq!(ms.top_n(1), vec![String::from("Five")]);
        assert_eq!(ms.bottom_n(1), vec![String::from("One")]);
    }
}
