// OSTEP 27.1~27.4 ↔ Rust 16.1, 16.3 — c/thread_api.c와 같은 일을 Rust std로 한다.
//
//   pthread_create(&t, NULL, f, &arg)   ↔ thread::spawn(move || ...)    인자는 move로 소유권째 넘긴다
//   pthread_join(t, (void**)&ret)       ↔ handle.join() -> Result<T>    반환값이 타입 T로 온다(malloc 불필요)
//   pthread_mutex_lock/unlock           ↔ m.lock() → MutexGuard, drop되면 unlock
//   pthread_cond_wait(&c, &m)           ↔ c.wait(guard) → guard          락을 쥔 guard를 넘겨야만 호출 가능
//   pthread_cond_signal/broadcast       ↔ c.notify_one()/notify_all()
//
// 실행: cargo run
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

struct Arg {
    id: usize,
    n: u64,
}

struct Ret {
    id: usize,
    sum: u64,
}

fn main() {
    let total = Arc::new(Mutex::new(0u64));
    let ready = Arc::new((Mutex::new(false), Condvar::new()));

    let args = vec![
        Arg { id: 0, n: 10 },
        Arg { id: 1, n: 100 },
        Arg { id: 2, n: 1000 },
    ];

    let mut handles = Vec::new();
    for a in args {
        let total = Arc::clone(&total);
        let ready = Arc::clone(&ready);
        handles.push(thread::spawn(move || {
            // main이 ready=true로 바꿀 때까지 잠든다. while로 다시 검사하는 이유는 30장(Mesa semantics, spurious wakeup)
            let (lock, cvar) = &*ready;
            let mut started = lock.lock().unwrap();
            while !*started {
                started = cvar.wait(started).unwrap();
            }
            drop(started); // 기다리기용 락은 여기서 놓는다

            let s: u64 = (1..=a.n).sum();
            *total.lock().unwrap() += s;

            Ret { id: a.id, sum: s } // C처럼 heap 포인터를 돌려줄 필요 없이 값으로 반환
        }));
    }

    {
        let (lock, cvar) = &*ready;
        *lock.lock().unwrap() = true;
        cvar.notify_all();
    }

    for h in handles {
        let r = h.join().unwrap(); // join 순서 = 출력 순서
        println!("thread {}: sum={}", r.id, r.sum);
    }
    println!("total={}", *total.lock().unwrap());
}
