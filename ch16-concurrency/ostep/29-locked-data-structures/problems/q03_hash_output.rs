// 문제 q03 — 유형: 출력 예측 | 난이도: ★★☆ | OSTEP 29.4 Concurrent Hash Table
// 질문: (1) 출력 다섯 줄을 정확히 적어라. (모두 join 뒤에 출력하므로 확정된다)
//       (2) 마지막 단계에서 4개 스레드가 같은 key 7을 서로 다른 값으로 insert한다.
//           len은 확정되지만 get(7)의 값은 확정되지 않는다. 각각 왜 그런가?
// 확인: rustc --edition 2021 q03_hash_output.rs && ./q03_hash_output
use std::sync::{Arc, Mutex};
use std::thread;

struct Table {
    buckets: Vec<Mutex<Vec<(u64, u64)>>>,
}

impl Table {
    fn new(n: usize) -> Self {
        Table {
            buckets: (0..n).map(|_| Mutex::new(Vec::new())).collect(),
        }
    }

    fn insert(&self, key: u64, val: u64) {
        let idx = (key % self.buckets.len() as u64) as usize;
        let mut b = self.buckets[idx].lock().unwrap();
        if let Some(e) = b.iter_mut().find(|e| e.0 == key) {
            e.1 = val;
            return;
        }
        b.push((key, val));
    }

    fn get(&self, key: u64) -> Option<u64> {
        let idx = (key % self.buckets.len() as u64) as usize;
        let b = self.buckets[idx].lock().unwrap();
        let found = b.iter().find(|e| e.0 == key).map(|e| e.1);
        found
    }

    fn len(&self) -> usize {
        self.buckets.iter().map(|b| b.lock().unwrap().len()).sum()
    }

    fn sum_values(&self) -> u64 {
        self.buckets
            .iter()
            .map(|b| b.lock().unwrap().iter().map(|e| e.1).sum::<u64>())
            .sum()
    }
}

fn main() {
    let table = Arc::new(Table::new(16));

    let mut hs = Vec::new();
    for t in 0..4u64 {
        let table = Arc::clone(&table);
        hs.push(thread::spawn(move || {
            for k in t * 100..t * 100 + 100 {
                table.insert(k, k * 2);
            }
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    println!("len = {}", table.len());
    println!("get(250) = {:?}", table.get(250));
    println!("get(1000) = {:?}", table.get(1000));
    println!("sum = {}", table.sum_values());

    let mut hs = Vec::new();
    for t in 0..4u64 {
        let table = Arc::clone(&table);
        hs.push(thread::spawn(move || table.insert(7, 1000 + t)));
    }
    for h in hs {
        h.join().unwrap();
    }
    println!("len after same-key inserts = {}", table.len());
}
