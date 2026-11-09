// OSTEP 28.11 Fetch-And-Add (ticket lock) / 28.13 Just Yield, Baby
// ticket lock: fetch_add로 번호표를 뽑고, now_serving이 내 번호가 될 때까지 기다린다.
// 도착 순서대로 락을 얻으므로 starvation이 없다(fairness). test-and-set spin lock에는 이 보장이 없다.
//
// 실행: cargo run --release            (spin으로 기다림)
//       cargo run --release -- yield   (기다리는 동안 thread::yield_now로 CPU 양보)
use std::cell::UnsafeCell;
use std::env;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;

static USE_YIELD: AtomicBool = AtomicBool::new(false);

pub struct TicketLock<T> {
    next_ticket: AtomicUsize,
    now_serving: AtomicUsize,
    data: UnsafeCell<T>,
}

unsafe impl<T: Send> Sync for TicketLock<T> {}

impl<T> TicketLock<T> {
    pub fn new(data: T) -> Self {
        TicketLock {
            next_ticket: AtomicUsize::new(0),
            now_serving: AtomicUsize::new(0),
            data: UnsafeCell::new(data),
        }
    }

    pub fn lock(&self) -> TicketGuard<'_, T> {
        let my = self.next_ticket.fetch_add(1, Ordering::Relaxed); // 번호표 뽑기(원자적)
        while self.now_serving.load(Ordering::Acquire) != my {
            if USE_YIELD.load(Ordering::Relaxed) {
                // 28.13: spin 대신 CPU를 양보. 스레드가 코어 수보다 많을 때 효과가 크다.
                thread::yield_now();
            } else {
                std::hint::spin_loop();
            }
        }
        TicketGuard { lock: self }
    }
}

pub struct TicketGuard<'a, T> {
    lock: &'a TicketLock<T>,
}

unsafe impl<T: Sync> Sync for TicketGuard<'_, T> {}

impl<T> Deref for TicketGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        unsafe { &*self.lock.data.get() }
    }
}

impl<T> DerefMut for TicketGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        unsafe { &mut *self.lock.data.get() }
    }
}

impl<T> Drop for TicketGuard<'_, T> {
    fn drop(&mut self) {
        // 다음 번호를 부른다. 락을 쥔 스레드만 now_serving을 바꾸므로 load+store로도 되지만 fetch_add가 간단하다.
        self.lock.now_serving.fetch_add(1, Ordering::Release);
    }
}

fn main() {
    if env::args().nth(1).as_deref() == Some("yield") {
        USE_YIELD.store(true, Ordering::Relaxed);
    }

    // (카운터, 마지막으로 락을 얻은 스레드, 현재 연속 횟수, 최대 연속 횟수)
    // ticket lock은 경쟁 중일 때 번호표 순서로 돌아가므로 한 스레드가 연달아 독점하는 길이(max streak)가 짧다.
    // 이 값은 스케줄링에 따라 실행마다 다르다.
    let state = Arc::new(TicketLock::new((0u64, usize::MAX, 0u64, 0u64)));
    // 먼저 만든 스레드가 혼자 수천 번 돌아 버리지 않도록 4개가 모두 준비된 뒤 함께 출발시킨다
    let start = Arc::new(Barrier::new(4));
    let mut handles = Vec::new();
    for id in 0..4 {
        let state = Arc::clone(&state);
        let start = Arc::clone(&start);
        handles.push(thread::spawn(move || {
            start.wait();
            for _ in 0..50_000 {
                let mut g = state.lock();
                g.0 += 1;
                if g.1 == id {
                    g.2 += 1;
                } else {
                    g.1 = id;
                    g.2 = 1;
                }
                if g.2 > g.3 {
                    g.3 = g.2;
                }
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let g = state.lock();
    println!("counter = {}", g.0);
    println!("max streak by one thread = {}", g.3);
}
