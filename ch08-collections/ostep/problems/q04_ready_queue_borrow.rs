// 문제 q04 — 유형: 컴파일될까? | 난이도: ★☆☆ | OSTEP 7.7 Round Robin (run queue) / Rust 8.1 벡터
// 질문: 준비 큐 앞의 작업을 "실행 중"으로 잡아 둔 채 새 작업이 도착했다.
//   (1) 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 어떤 에러(E번호)가 나는가?
//   (2) 실제 OS의 스케줄러처럼 "실행 중인 작업은 준비 큐에서 빠진다"는 모델로 고쳐라.
// 확인: rustc --edition 2021 q04_ready_queue_borrow.rs
use std::collections::VecDeque;

fn main() {
    let mut ready: VecDeque<String> = VecDeque::new();
    ready.push_back(String::from("A"));
    ready.push_back(String::from("B"));

    let current = &ready[0]; // 지금 CPU에서 도는 작업
    ready.push_back(String::from("C")); // timer interrupt 중에 새 작업 C 도착

    println!("running {}", current);
}
