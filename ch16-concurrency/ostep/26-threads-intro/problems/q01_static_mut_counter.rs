// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | OSTEP 26.2 Why It Gets Worse: Shared Data
// 질문: C의 전역 카운터(static int counter)를 Rust의 `static mut`으로 그대로 옮겼다.
//       (1) 컴파일될까? 안 된다면 어떤 에러가 몇 군데에서 나올까?
//       (2) 에러가 가리키는 곳을 `unsafe { }`로 감싸면 컴파일된다. 그때 출력은 2000000일까?
//       (3) 이 경험에서 "Rust가 data race를 막는다"는 말의 정확한 범위를 한 문장으로 적어 보라.
// 확인: rustc --edition 2021 q01_static_mut_counter.rs
use std::thread;

static mut COUNTER: u64 = 0;

fn main() {
    let mut handles = Vec::new();
    for _ in 0..2 {
        handles.push(thread::spawn(|| {
            for _ in 0..1_000_000 {
                COUNTER += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("COUNTER = {}", COUNTER);
}
