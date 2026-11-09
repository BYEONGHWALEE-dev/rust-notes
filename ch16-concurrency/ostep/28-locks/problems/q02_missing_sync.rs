// 문제 q02 — 유형: 컴파일될까? | 난이도: ★★☆ | OSTEP 28.3 Building A Lock ↔ Rust 16.4 Sync와 Send
// 이번엔 guard 대신 클로저를 받는 API(with_lock)로 SpinLock을 만들었다. 그런데 `unsafe impl Sync` 줄을 빠뜨렸다.
// 질문: (1) 컴파일될까? 안 된다면 에러 코드와, 컴파일러가 "무엇이 Sync가 아니다"라고 지목할지 적어라.
//       (2) 에러를 없애려고 `unsafe impl<T> Sync for SpinLock<T> {}`(T에 조건 없음)를 추가했다.
//           이번엔 컴파일된다. 무엇이 위험해지나? (힌트: T = Rc<i32>)
//       (3) 올바른 한 줄을 적어라.
// 확인: rustc --edition 2021 q02_missing_sync.rs
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

pub struct SpinLock<T> {
    locked: AtomicBool,
    data: UnsafeCell<T>,
}

impl<T> SpinLock<T> {
    pub fn new(data: T) -> Self {
        SpinLock {
            locked: AtomicBool::new(false),
            data: UnsafeCell::new(data),
        }
    }

    pub fn with_lock<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
        while self.locked.swap(true, Ordering::Acquire) {
            std::hint::spin_loop();
        }
        let r = f(unsafe { &mut *self.data.get() });
        self.locked.store(false, Ordering::Release);
        r
    }
}

fn main() {
    let lock = Arc::new(SpinLock::new(0u64));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let lock = Arc::clone(&lock);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                lock.with_lock(|n| *n += 1);
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("{}", lock.with_lock(|n| *n));
}
