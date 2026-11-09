// 문제 q01 — 유형: 구현 | 난이도: ★★★ | OSTEP 28.6~28.9 Test And Set / Spin Lock / CAS
// 로드맵 3단계 "직접 만들기". xv6 포팅 마일스톤 2(spinlock: acquire/release)의 Rust 버전 연습이다.
// 질문: (1) todo!() 네 곳을 채워 SpinLock<T>를 완성하라.
//           - lock(): locked를 false → true로 바꾸는 데 성공할 때까지 돈다(swap 또는 compare_exchange).
//           - Deref / DerefMut: UnsafeCell::get()이 주는 *mut T를 참조로 바꾼다(unsafe 블록 필요).
//           - Drop: locked를 false로 되돌린다.
//       (2) 각 원자 연산에 어떤 Ordering(Acquire/Release/Relaxed)을 쓸지 정하고 이유를 한 줄씩 적어라.
//       (3) 완성 후 출력은? (join 뒤 출력이라 확정된다)
//       (4) `unsafe impl<T: Send> Sync for SpinLock<T> {}` 줄은 왜 필요한가? 지우면? (→ q02)
// 확인: rustc --edition 2021 q01_spinlock_skeleton.rs   (채우기 전에도 컴파일은 된다. 실행하면 todo!()에서 panic)
// unsafe, UnsafeCell은 19장 "안전하지 않은 러스트" 미리 보기다.
use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

pub struct SpinLock<T> {
    locked: AtomicBool,
    data: UnsafeCell<T>,
}

unsafe impl<T: Send> Sync for SpinLock<T> {}

impl<T> SpinLock<T> {
    pub const fn new(data: T) -> Self {
        SpinLock {
            locked: AtomicBool::new(false),
            data: UnsafeCell::new(data),
        }
    }

    pub fn lock(&self) -> SpinLockGuard<'_, T> {
        let _ = Ordering::Acquire; // 채운 뒤 지워도 된다(unused import 경고 방지용)
        todo!("locked를 false→true로 바꿀 때까지 spin한 뒤 SpinLockGuard {{ lock: self }} 반환")
    }
}

pub struct SpinLockGuard<'a, T> {
    lock: &'a SpinLock<T>,
}

impl<T> Deref for SpinLockGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        todo!()
    }
}

impl<T> DerefMut for SpinLockGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        todo!()
    }
}

impl<T> Drop for SpinLockGuard<'_, T> {
    fn drop(&mut self) {
        todo!()
    }
}

fn main() {
    let counter = Arc::new(SpinLock::new(0u64));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..100_000 {
                *counter.lock() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("counter = {}", *counter.lock());
}
