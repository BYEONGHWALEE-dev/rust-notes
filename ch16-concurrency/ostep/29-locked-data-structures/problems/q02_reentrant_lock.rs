// 문제 q02 — 유형: 고쳐 보세요 | 난이도: ★★☆ | OSTEP 29.2 Concurrent Linked Lists / 29.4 Concurrent Hash Table
// insert_if_absent는 "없을 때만 넣기"다. 안에서 self.get()을 불러 재사용했다.
// 질문: (1) 컴파일될까? 실행하면 main은 어떻게 될까?
//       (2) "그럼 락을 먼저 놓고 get을 부른 뒤 다시 잡아 넣으면 되겠지"라고 고치면 어떤 다른 버그가 생기나?
//           (여러 스레드가 같은 key로 동시에 insert_if_absent를 부르는 경우)
//       (3) 올바르게 고쳐라.
// 확인: rustc --edition 2021 q02_reentrant_lock.rs && ./q02_reentrant_lock
use std::sync::Mutex;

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

    pub fn get(&self, key: u64) -> Option<u64> {
        let b = self.bucket(key).lock().unwrap();
        let found = b.iter().find(|e| e.0 == key).map(|e| e.1);
        found
    }

    pub fn insert_if_absent(&self, key: u64, val: u64) -> bool {
        let mut b = self.bucket(key).lock().unwrap();
        if self.get(key).is_some() {
            return false;
        }
        b.push((key, val));
        true
    }
}

fn main() {
    let t = BucketHash::new(8);
    println!("{}", t.insert_if_absent(1, 10));
    println!("{}", t.insert_if_absent(1, 20));
    println!("{:?}", t.get(1));
}
