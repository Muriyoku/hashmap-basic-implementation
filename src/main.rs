use std::fmt::Debug;

struct BasicHashMap<K, V> {
    buckets: Vec<Option<(K, V)>>, // (K, V) is a tuple
}

impl<K, V> BasicHashMap<K, V>
where
    K: std::hash::Hash + Eq + Debug + std::clone::Clone,
    V: Debug + std::clone::Clone,
{
    fn new(size: usize) -> Self {
        Self {
            buckets: vec![None; size], // creates a vector with size elements initilized with None
        }
    }

    fn insert(&mut self, key: K, value: V)
    where
        K: std::hash::Hash,
    {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::Hasher;

        let mut hasher: DefaultHasher = DefaultHasher::new();
        key.hash(&mut hasher);
        let index: usize = (hasher.finish() as usize) % self.buckets.len();

        self.buckets[index] = Some((key, value))
    }

    fn get(&self, key: K) -> Option<&V> 
    where 
        K: std::hash::Hash 
    {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::Hasher;

        let mut hasher: DefaultHasher = DefaultHasher::new();
        key.hash(&mut hasher);
        let index: usize = (hasher.finish() as usize) % self.buckets.len();

        self.buckets[index].as_ref().map(|(_, v)| v)
    }
}

fn main() {
    let mut hash_map: BasicHashMap<String, i32> = BasicHashMap::new(10);

    hash_map.insert(String::from("Sekiro"), 12);
    hash_map.insert(String::from("Darksouls Remastered"), 2);
    hash_map.insert(String::from("Darksouls II: Scholar of first sin"), 12);
    hash_map.insert(String::from("Darksouls III"), 2);

    println!("{:?}", hash_map.get("Nioh".to_string()));
}
