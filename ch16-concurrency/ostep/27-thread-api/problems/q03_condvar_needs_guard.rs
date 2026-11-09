// 문제 q03 — 유형: 컴파일될까? | 난이도: ★★☆ | OSTEP 27.4 Condition Variables
// 질문: C의 pthread_cond_wait(&cond, &mutex)처럼 Condvar::wait에 Mutex를 넘겼다.
//       (1) 컴파일될까? 안 된다면 에러 종류와 이유는?
//       (2) 이 API 설계가 막아 주는 C의 버그는 무엇인가? (OSTEP 27.4: wait를 부를 때 락을 쥐고 있어야 한다)
//       (3) 고쳐서 "done"이 출력되게 하라. wait_while을 쓰는 버전도 써 보라.
// 확인: rustc --edition 2021 q03_condvar_needs_guard.rs
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

fn main() {
    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let pair2 = Arc::clone(&pair);

    let h = thread::spawn(move || {
        let (lock, cvar) = &*pair2;
        *lock.lock().unwrap() = true;
        cvar.notify_one();
    });

    let (lock, cvar) = &*pair;
    while !*lock.lock().unwrap() {
        cvar.wait(lock).unwrap();
    }
    h.join().unwrap();
    println!("done");
}
