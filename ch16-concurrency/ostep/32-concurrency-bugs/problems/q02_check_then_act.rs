// 문제 q02 — 유형: 컴파일될까? + 고쳐 보세요 | 난이도: ★★☆ | OSTEP 32.2 Atomicity-Violation Bugs
// 잔액이 충분할 때만 출금한다. 두 스레드가 동시에 80씩 출금하려 한다(초기 잔액 100).
// 질문: (1) 컴파일될까? data race가 있나?
//       (2) 출력될 수 있는 값을 모두 적어라. 의도(잔액은 절대 음수가 아니다)가 깨질 수 있나?
//       (3) 고쳐서 항상 "balance = 20"이 나오게 하라.
// 확인: rustc --edition 2021 q02_check_then_act.rs && ./q02_check_then_act
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn withdraw(balance: &Mutex<i64>, amt: i64) {
    let enough = *balance.lock().unwrap() >= amt;
    if enough {
        thread::sleep(Duration::from_millis(10)); // 다른 일을 하다가
        *balance.lock().unwrap() -= amt;
    }
}

fn main() {
    let balance = Arc::new(Mutex::new(100i64));
    let mut hs = Vec::new();
    for _ in 0..2 {
        let b = Arc::clone(&balance);
        hs.push(thread::spawn(move || withdraw(&b, 80)));
    }
    for h in hs {
        h.join().unwrap();
    }
    println!("balance = {}", *balance.lock().unwrap());
}
