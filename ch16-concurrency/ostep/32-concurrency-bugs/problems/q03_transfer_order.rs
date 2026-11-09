// 문제 q03 — 유형: 고쳐 보세요 | 난이도: ★★★ | OSTEP 32.3 Prevention: Circular Wait
// 계좌 3개 사이에서 스레드 3개가 원형으로 송금한다: 0→1, 1→2, 2→0.
// 질문: (1) 컴파일될까? 실행하면 항상 끝날까? 멈춘다면 OSTEP의 deadlock 네 조건이 각각 어디서 성립하는지 짚어라.
//       (2) 락 순서(lock ordering)로 고쳐라. 고친 뒤 출력은? (join 뒤 출력이라 확정)
//       (3) 고친 transfer에 from == to(자기 자신에게 송금)가 들어오면? 처리하라.
// 확인: rustc --edition 2021 q03_transfer_order.rs && ./q03_transfer_order   (멈추면 Ctrl-C)
use std::sync::{Arc, Mutex};
use std::thread;

fn transfer(accounts: &[Mutex<i64>], from: usize, to: usize, amt: i64) {
    let mut f = accounts[from].lock().unwrap();
    let mut t = accounts[to].lock().unwrap();
    *f -= amt;
    *t += amt;
}

fn main() {
    let accounts: Arc<Vec<Mutex<i64>>> = Arc::new(vec![Mutex::new(100), Mutex::new(100), Mutex::new(100)]);
    let mut hs = Vec::new();
    for i in 0..3 {
        let accounts = Arc::clone(&accounts);
        hs.push(thread::spawn(move || {
            for _ in 0..100_000 {
                transfer(&accounts, i, (i + 1) % 3, 1);
            }
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    let balances: Vec<i64> = accounts.iter().map(|m| *m.lock().unwrap()).collect();
    println!("{:?} total = {}", balances, balances.iter().sum::<i64>());
}
