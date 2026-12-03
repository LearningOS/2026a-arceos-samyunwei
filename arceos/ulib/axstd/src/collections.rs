pub use alloc::collections::*;
use alloc::vec::Vec;
use core::hash::{Hash,Hasher};
use core::mem;

struct FnvHasher(u64);

impl Hasher for FnvHasher {

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes{
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

struct Entry<K,V>{
    hash:u64,
    key:K,
    value:V,
}

pub struct HashMap<K,V>{
    buckets: Vec<Vec<Entry<K,V>>>,
    len:usize
}

impl <K,V> HashMap<K,V> {

    pub const fn new()->Self{
        Self{
            buckets:Vec::new(),
            len:0
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K,&V)> + '_{
        self.buckets.iter().flatten().map(|entry|(&entry.key,&entry.value))
    }
    

    fn bucket_index(hash:u64,bucket_count:usize) ->usize{
        (hash % bucket_count as u64) as usize
    }

    fn grow(&mut self){
        let new_count = (self.buckets.len() * 2).max(8);
        let mut new_buckets = Vec::new();

        new_buckets.resize_with(new_count, Vec::new);

        for entry in mem::take(&mut self.buckets).into_iter().flatten(){
            let index = Self::bucket_index(entry.hash, new_count);
            new_buckets[index].push(entry);
        }
        self.buckets = new_buckets;
    }
}


impl <K:Eq + Hash,V>HashMap<K,V> {
    pub fn insert(&mut self,key:K,value:V) -> Option<V>{
        let mut hasher = FnvHasher(0xcbf2_9ce4_8422_2325);
        key.hash(&mut hasher);
        let hash = hasher.finish();

        if self.buckets.is_empty(){
            self.grow();
        }

        let mut index = Self::bucket_index(hash,self.buckets.len());
        for entry in &mut self.buckets[index]{
            if entry.hash == hash && entry.key == key{
                return Some(mem::replace(&mut entry.value, value));
            }
        }

        if self.len == self.buckets.len(){
            self.grow();
            index = Self::bucket_index(hash, self.buckets.len());
        }

        self.buckets[index].push(Entry{hash,key,value});
        self.len += 1;
        None
    }    
}