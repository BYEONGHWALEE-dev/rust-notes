// OSTEP 28장 Locks — 직접 만든 SpinLock<T>로 26장의 카운터를 보호한다.
// 실행: cargo run --release
mod spinlock;

use spinlock::SpinLock;
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(SpinLock::new(0u64));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..100_000 {
                let mut g = counter.lock();
                *g += 1;
            } // 반복마다 g가 drop → unlock
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("counter = {}", *counter.lock());

    // guard가 살아 있는 동안은 try_lock이 실패하고, drop하면 성공한다.
    let g = counter.lock();
    println!("try_lock while held: {}", counter.try_lock().is_some());
    drop(g);
    println!("try_lock after drop: {}", counter.try_lock().is_some());
}
