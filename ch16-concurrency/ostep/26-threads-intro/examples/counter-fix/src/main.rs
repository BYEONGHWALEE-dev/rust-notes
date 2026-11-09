// OSTEP 26.2 Why It Gets Worse: Shared Data / 26.4 The Wish For Atomicity
// ↔ Rust 16.3 공유 상태 동시성
//
// C 예제(c/race_counter.c)와 같은 일을 Rust로 한다: 스레드 2개가 카운터를 LOOPS번씩 증가.
// C처럼 "그냥 공유 변수를 증가"시키는 코드는 Rust에서 컴파일되지 않는다:
//
//     let mut counter = 0;
//     let h1 = thread::spawn(|| for _ in 0..LOOPS { counter += 1; });
//     // error[E0373]: closure may outlive the current function, but it borrows `counter`
//
// 그래서 공유하려면 타입으로 "어떻게 동기화하는지"를 드러내야 한다. 세 가지 방법을 비교한다.
// 실행: cargo run --release
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

const THREADS: usize = 2;
const LOOPS: usize = 1_000_000;

// 1) Arc<Mutex<usize>>: critical section(counter += 1)을 락으로 감싼다. OSTEP 28장의 lock과 같다.
fn with_mutex() -> usize {
    let counter = Arc::new(Mutex::new(0usize));
    let mut handles = Vec::new();
    for _ in 0..THREADS {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..LOOPS {
                *counter.lock().unwrap() += 1; // 이 문장이 끝날 때 MutexGuard가 drop되어 unlock
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let n = *counter.lock().unwrap();
    n
}

// 2) Arc<AtomicUsize>: 하드웨어 원자 명령(fetch-and-add, OSTEP 28.11)으로 load-add-store를 한 번에.
//    AtomicUsize는 책 16.3 끝에서 이름만 나온다(std::sync::atomic).
fn with_atomic() -> usize {
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();
    for _ in 0..THREADS {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..LOOPS {
                // Relaxed로 충분하다: 이 값으로 다른 메모리를 보호하지 않고, 최종 값은 join 뒤에 읽기 때문
                counter.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    counter.load(Ordering::SeqCst)
}

// 3) 공유하지 않기: 각 스레드가 자기 지역 카운터를 세고 join으로 돌려준다.
//    공유 상태가 없으면 race도 없다. 가장 빠르다.
fn with_join() -> usize {
    let mut handles = Vec::new();
    for _ in 0..THREADS {
        handles.push(thread::spawn(|| {
            let mut local = 0usize;
            for _ in 0..LOOPS {
                local += 1;
            }
            local
        }));
    }
    handles.into_iter().map(|h| h.join().unwrap()).sum()
}

fn main() {
    let expected = THREADS * LOOPS;
    println!("mutex  : expected={} actual={}", expected, with_mutex());
    println!("atomic : expected={} actual={}", expected, with_atomic());
    println!("join   : expected={} actual={}", expected, with_join());
}
