// OSTEP 29.4 Concurrent Hash Table (그림 29.10) — bucket마다 락 하나(fine-grained locking)
// 서로 다른 bucket에 넣는 스레드는 동시에 진행할 수 있다. 전체에 락 하나(Mutex<HashMap>)보다 확장성이 좋다.
// OSTEP 29.2의 "리스트 하나에 락 하나"를 bucket 수만큼 둔 구조다.
//
// 실행: cargo run --release
use std::sync::{Arc, Mutex};
use std::thread;

pub struct BucketHash {
    buckets: Vec<Mutex<Vec<(u64, u64)>>>,
}

impl BucketHash {
    pub fn new(n: usize) -> Self {
        let mut buckets = Vec::with_capacity(n);
        for _ in 0..n {
            buckets.push(Mutex::new(Vec::new()));
        }
        BucketHash { buckets }
    }

    fn bucket(&self, key: u64) -> &Mutex<Vec<(u64, u64)>> {
        &self.buckets[(key % self.buckets.len() as u64) as usize]
    }

    // 있으면 값을 바꾸고 이전 값을, 없으면 추가하고 None을 돌려준다.
    // 검색과 삽입을 같은 락 안에서 한다(나눠서 하면 check-then-act race, 32장 atomicity violation).
    pub fn insert(&self, key: u64, val: u64) -> Option<u64> {
        let mut b = self.bucket(key).lock().unwrap();
        for e in b.iter_mut() {
            if e.0 == key {
                let old = e.1;
                e.1 = val;
                return Some(old);
            }
        }
        b.push((key, val));
        None
    }

    pub fn get(&self, key: u64) -> Option<u64> {
        let b = self.bucket(key).lock().unwrap();
        let found = b.iter().find(|e| e.0 == key).map(|e| e.1);
        found
    }

    // bucket을 하나씩 잠그며 센다. 전체를 한 번에 잠그지 않으므로 동시에 삽입 중이면 "그 순간의 정확한 값"은 아니다.
    pub fn len(&self) -> usize {
        self.buckets.iter().map(|b| b.lock().unwrap().len()).sum()
    }
}

fn main() {
    let table = Arc::new(BucketHash::new(101));
    let mut hs = Vec::new();
    for t in 0..4u64 {
        let table = Arc::clone(&table);
        hs.push(thread::spawn(move || {
            for k in t * 1000..(t + 1) * 1000 {
                table.insert(k, k * k);
            }
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    println!("len = {}", table.len());
    println!("get(30) = {:?}", table.get(30));
    println!("get(3999) = {:?}", table.get(3999));
    println!("get(4000) = {:?}", table.get(4000));
    println!("insert(30, 0) = {:?}", table.insert(30, 0));
    println!("len = {}", table.len());
}
