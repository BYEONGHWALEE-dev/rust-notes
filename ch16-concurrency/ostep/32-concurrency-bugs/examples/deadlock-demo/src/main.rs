// OSTEP 32.3 Deadlock Bugs — Rust는 deadlock을 막지 못한다. 컴파일은 아무 경고 없이 된다.
// 계좌 두 개 사이에서 스레드 A는 0→1, 스레드 B는 1→0으로 송금한다(락 두 개를 반대 순서로).
//   bad     : 출금 계좌 → 입금 계좌 순서로 잠근다. 첫 송금에서 sleep으로 "첫 락 직후 전환"을 흉내 내 거의 매번 멈춘다.
//   ordered : 항상 번호가 작은 계좌부터 잠근다(Prevention: Circular Wait — total ordering). 반드시 끝난다.
//   trylock : 두 번째 락을 try_lock으로 시도하고 실패하면 첫 락을 놓고 다시(Prevention: Hold-and-wait/No Preemption 완화).
//             deadlock은 없지만 livelock 가능성이 있다.
//
// 실행: cargo run --release -- ordered
//       cargo run --release -- trylock
//       cargo run --release -- bad      (멈추면 Ctrl-C)
use std::env;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Bad,
    Ordered,
    TryLock,
}

fn transfer(accounts: &[Mutex<i64>], from: usize, to: usize, amt: i64, mode: Mode, first_time: bool) {
    match mode {
        Mode::Bad => {
            let mut a = accounts[from].lock().unwrap();
            if first_time {
                thread::sleep(Duration::from_millis(50));
            }
            let mut b = accounts[to].lock().unwrap();
            *a -= amt;
            *b += amt;
        }
        Mode::Ordered => {
            let (lo, hi) = if from < to { (from, to) } else { (to, from) };
            let mut l = accounts[lo].lock().unwrap();
            if first_time {
                thread::sleep(Duration::from_millis(50));
            }
            let mut h = accounts[hi].lock().unwrap();
            if from < to {
                *l -= amt;
                *h += amt;
            } else {
                *h -= amt;
                *l += amt;
            }
        }
        Mode::TryLock => {
            let mut attempt = 0;
            loop {
                let mut a = accounts[from].lock().unwrap();
                // 첫 시도에만 sleep: 재시도마다 둘 다 같은 박자로 잠들면 서로 계속 양보만 하는 livelock이 된다
                if first_time && attempt == 0 {
                    thread::sleep(Duration::from_millis(50));
                }
                attempt += 1;
                match accounts[to].try_lock() {
                    Ok(mut b) => {
                        *a -= amt;
                        *b += amt;
                        return;
                    }
                    Err(_) => {
                        drop(a); // 쥔 것을 놓고 다시 시도
                        thread::yield_now();
                    }
                }
            }
        }
    }
}

fn main() {
    let mode = match env::args().nth(1).as_deref() {
        Some("bad") => Mode::Bad,
        Some("trylock") => Mode::TryLock,
        _ => Mode::Ordered,
    };
    let accounts = Arc::new(vec![Mutex::new(1000i64), Mutex::new(1000i64)]);

    let a = {
        let accounts = Arc::clone(&accounts);
        thread::spawn(move || {
            for i in 0..1000 {
                transfer(&accounts, 0, 1, 1, mode, i == 0);
            }
        })
    };
    let b = {
        let accounts = Arc::clone(&accounts);
        thread::spawn(move || {
            for i in 0..1000 {
                transfer(&accounts, 1, 0, 2, mode, i == 0);
            }
        })
    };
    a.join().unwrap();
    b.join().unwrap();

    let x = *accounts[0].lock().unwrap();
    let y = *accounts[1].lock().unwrap();
    println!("account0 = {}, account1 = {}, total = {}", x, y, x + y);
}
