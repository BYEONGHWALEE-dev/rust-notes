// 문제 q03 — 유형: 출력 예측 | 난이도: ★☆☆ | OSTEP 30.2 Producer/Consumer
// producer 1개, consumer 1개, 용량 2짜리 버퍼(Mutex<VecDeque> + Condvar 2개).
// 질문: (1) 출력 두 줄을 정확히 적어라. 실행할 때마다 같을까? 왜?
//       (2) producer를 2개로 늘리면(각자 1..=5를 보냄) 첫 줄은 확정될까? 둘째 줄은?
// 확인: rustc --edition 2021 q03_pc_output.rs && ./q03_pc_output
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

struct Buf {
    q: Mutex<VecDeque<Option<u32>>>,
    not_full: Condvar,
    not_empty: Condvar,
}

const CAP: usize = 2;

fn put(b: &Buf, v: Option<u32>) {
    let mut q = b.not_full.wait_while(b.q.lock().unwrap(), |q| q.len() == CAP).unwrap();
    q.push_back(v);
    b.not_empty.notify_one();
}

fn get(b: &Buf) -> Option<u32> {
    let mut q = b.not_empty.wait_while(b.q.lock().unwrap(), |q| q.is_empty()).unwrap();
    let v = q.pop_front().unwrap();
    b.not_full.notify_one();
    v
}

fn main() {
    let b = Arc::new(Buf {
        q: Mutex::new(VecDeque::new()),
        not_full: Condvar::new(),
        not_empty: Condvar::new(),
    });

    let b2 = Arc::clone(&b);
    let consumer = thread::spawn(move || {
        let mut got = Vec::new();
        while let Some(x) = get(&b2) {
            got.push(x);
        }
        got
    });

    for i in 1..=5 {
        put(&b, Some(i));
    }
    put(&b, None);

    let got = consumer.join().unwrap();
    println!("{:?}", got);
    println!("sum = {}", got.iter().sum::<u32>());
}
