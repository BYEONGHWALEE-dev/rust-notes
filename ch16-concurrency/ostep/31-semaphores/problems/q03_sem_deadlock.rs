// 문제 q03 — 유형: 고쳐 보세요 | 난이도: ★★★ | OSTEP 31.4 Adding Mutual Exclusion (그림 31.11~31.12)
// bounded buffer에 락을 더했다. 버퍼는 Mutex가 소유하고, empty/full은 semaphore다.
// 질문: (1) 컴파일될까? (2) 실행하면 무엇이 출력되고 어떻게 되나? 단계별로 설명하라.
//       (3) 고쳐서 "sum = 55"가 나오게 하라. 고친 원리를 한 문장으로.
// 확인: rustc --edition 2021 q03_sem_deadlock.rs && ./q03_sem_deadlock   (멈추면 Ctrl-C)
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

pub struct Semaphore {
    value: Mutex<i64>,
    cond: Condvar,
}

impl Semaphore {
    pub fn new(value: i64) -> Self {
        Semaphore {
            value: Mutex::new(value),
            cond: Condvar::new(),
        }
    }
    pub fn wait(&self) {
        let mut v = self
            .cond
            .wait_while(self.value.lock().unwrap(), |v| *v <= 0)
            .unwrap();
        *v -= 1;
    }
    pub fn post(&self) {
        let mut v = self.value.lock().unwrap();
        *v += 1;
        self.cond.notify_one();
    }
}

fn main() {
    let empty = Arc::new(Semaphore::new(2));
    let full = Arc::new(Semaphore::new(0));
    let buf = Arc::new(Mutex::new(VecDeque::<u32>::new()));

    let (e, f, b) = (Arc::clone(&empty), Arc::clone(&full), Arc::clone(&buf));
    let consumer = thread::spawn(move || {
        let mut sum = 0;
        for _ in 0..10 {
            let mut q = b.lock().unwrap(); // 버퍼 락을 먼저 잡고
            f.wait(); //                       찬 칸을 기다린다
            sum += q.pop_front().unwrap();
            drop(q);
            e.post();
        }
        sum
    });

    println!("start");
    thread::sleep(Duration::from_millis(100)); // consumer가 먼저 들어가게
    for i in 1..=10 {
        let mut q = buf.lock().unwrap();
        empty.wait();
        q.push_back(i);
        drop(q);
        full.post();
    }
    println!("sum = {}", consumer.join().unwrap());
}
