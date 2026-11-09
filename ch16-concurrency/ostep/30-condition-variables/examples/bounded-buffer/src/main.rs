// OSTEP 30.2 The Producer/Consumer (Bounded Buffer) Problem — 최종 해법(그림 30.10, 30.12)
// 락 하나 + CV 두 개(not_full: producer가 기다림, not_empty: consumer가 기다림) + while 재검사.
// Rust에서는 버퍼(VecDeque)를 Mutex가 소유하므로 락 없이 버퍼를 만지는 코드는 쓸 수 없다.
//
// 실행: cargo run --release
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

pub struct BoundedBuffer<T> {
    queue: Mutex<VecDeque<T>>,
    cap: usize,
    not_full: Condvar,
    not_empty: Condvar,
}

impl<T> BoundedBuffer<T> {
    pub fn new(cap: usize) -> Self {
        BoundedBuffer {
            queue: Mutex::new(VecDeque::with_capacity(cap)),
            cap,
            not_full: Condvar::new(),
            not_empty: Condvar::new(),
        }
    }

    pub fn put(&self, v: T) {
        let mut q = self.queue.lock().unwrap();
        // while: 깨어났을 때 다른 producer가 먼저 칸을 채웠을 수 있다(Mesa semantics).
        // Rust Condvar는 spurious wakeup도 허용하므로 어떤 경우든 반드시 다시 검사한다.
        while q.len() == self.cap {
            q = self.not_full.wait(q).unwrap();
        }
        q.push_back(v);
        // consumer만 기다리는 CV에 신호 → producer끼리 깨우는 일이 없다
        self.not_empty.notify_one();
    }

    pub fn get(&self) -> T {
        // wait_while: "조건이 참인 동안 기다린다" = while 루프를 대신 써 준다
        let mut q = self
            .not_empty
            .wait_while(self.queue.lock().unwrap(), |q| q.is_empty())
            .unwrap();
        let v = q.pop_front().unwrap();
        self.not_full.notify_one();
        v
    }
}

const PRODUCERS: u64 = 2;
const CONSUMERS: usize = 3;
const PER_PRODUCER: u64 = 1000;

fn main() {
    let buf: Arc<BoundedBuffer<Option<u64>>> = Arc::new(BoundedBuffer::new(4));

    let mut consumers = Vec::new();
    for _ in 0..CONSUMERS {
        let buf = Arc::clone(&buf);
        consumers.push(thread::spawn(move || {
            let (mut count, mut sum) = (0u64, 0u64);
            // None은 "끝" 표시(OSTEP의 -1과 같은 sentinel)
            while let Some(x) = buf.get() {
                count += 1;
                sum += x;
            }
            (count, sum)
        }));
    }

    let mut producers = Vec::new();
    for p in 0..PRODUCERS {
        let buf = Arc::clone(&buf);
        producers.push(thread::spawn(move || {
            for x in p * PER_PRODUCER + 1..=(p + 1) * PER_PRODUCER {
                buf.put(Some(x));
            }
        }));
    }
    for h in producers {
        h.join().unwrap();
    }
    // 모든 생산이 끝난 뒤 consumer 수만큼 종료 표시
    for _ in 0..CONSUMERS {
        buf.put(None);
    }

    let (mut count, mut sum) = (0, 0);
    for h in consumers {
        let (c, s) = h.join().unwrap();
        count += c; // consumer별 개수는 실행마다 다르다
        sum += s;
    }
    println!("consumed count = {}", count);
    println!("consumed sum = {}", sum);
}
