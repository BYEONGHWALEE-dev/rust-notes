// 문제 q04 — 유형: 출력 예측 | 난이도: ★★☆ | OSTEP 28.1 Locks: The Basic Idea ↔ Rust 15.3 Drop, 16.3 Mutex
// guard 패턴에서 "언제 unlock되는가"는 "언제 guard가 drop되는가"와 같다.
// 질문: (1) 세 줄의 출력을 예측하라(스레드 하나라 순서는 확정).
//       (2) `let _ = ...`와 `let _g = ...`는 무엇이 다른가?
//       (3) 직접 만든 SpinLock(q01)에서 `let _ = lock.lock();`을 쓰면 critical section이 보호될까?
// 확인: rustc --edition 2021 q04_let_underscore.rs && ./q04_let_underscore
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(0);

    let _ = m.lock().unwrap();
    println!("A: {}", m.try_lock().is_ok());

    let _g = m.lock().unwrap();
    println!("B: {}", m.try_lock().is_ok());

    drop(_g);
    println!("C: {}", m.try_lock().is_ok());
}
