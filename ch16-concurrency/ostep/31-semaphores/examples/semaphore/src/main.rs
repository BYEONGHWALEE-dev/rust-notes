// OSTEP 31장 Semaphores — std에는 semaphore가 없으므로 Mutex + Condvar로 직접 만든다(31.7, 그림 31.17 Zemaphore).
// 네 가지 용도를 차례로 보여 준다.
//   1) 31.2 binary semaphore = lock
//   2) 31.3 semaphore as condition variable (순서 맞추기: 부모가 자식을 기다림)
//   3) 31.4 bounded buffer (empty / full 세마포어 + 버퍼 락)
//   4) 31.5 reader-writer lock
//
// 실행: cargo run --release
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

pub struct Semaphore {
    value: Mutex<i64>,
    cond: Condvar,
}

impl Semaphore {
    pub fn new(value: i64) -> Self {
        Semaphore {
            value: Mutex::new(value),
            cond: Condvar::new(),
        }
    }

    // sem_wait: 값이 양수가 될 때까지 잠들었다가 1 줄인다.
    // Dijkstra 정의와 달리 값이 음수로 내려가지 않는다(OSTEP Zemaphore, Linux 구현과 같은 방식).
    pub fn wait(&self) {
        let mut v = self
            .cond
            .wait_while(self.value.lock().unwrap(), |v| *v <= 0)
            .unwrap();
        *v -= 1;
    }

    // sem_post: 1 늘리고 기다리는 스레드 하나를 깨운다.
    pub fn post(&self) {
        let mut v = self.value.lock().unwrap();
        *v += 1;
        self.cond.notify_one();
    }
}

// 1) binary semaphore(초기값 1)로 critical section 보호.
//    semaphore는 데이터를 소유하지 않으므로 Rust에서는 보호 대상을 "타입으로" 묶을 수 없다.
//    여기서는 AtomicU64를 load → store(원자적이지 않은 증가)로 써서, semaphore가 없으면 값이 깨지는 상황을 만든다.
fn demo_binary_semaphore() {
    let sem = Arc::new(Semaphore::new(1));
    let value = Arc::new(AtomicU64::new(0));
    let inside = Arc::new(AtomicUsize::new(0));
    let max_inside = Arc::new(AtomicUsize::new(0));

    let mut hs = Vec::new();
    for _ in 0..4 {
        let (sem, value, inside, max_inside) = (
            Arc::clone(&sem),
            Arc::clone(&value),
            Arc::clone(&inside),
            Arc::clone(&max_inside),
        );
        hs.push(thread::spawn(move || {
            for _ in 0..10_000 {
                sem.wait();
                let now = inside.fetch_add(1, Ordering::SeqCst) + 1;
                max_inside.fetch_max(now, Ordering::SeqCst);
                let v = value.load(Ordering::Relaxed);
                value.store(v + 1, Ordering::Relaxed); // 상호 배제가 있어야만 올바른 증가
                inside.fetch_sub(1, Ordering::SeqCst);
                sem.post();
            }
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    println!(
        "[1] binary semaphore: value={} max_inside={}",
        value.load(Ordering::SeqCst),
        max_inside.load(Ordering::SeqCst)
    );
}

// 2) 초기값 0: "자식이 끝났다"는 신호. 부모는 자식이 post할 때까지 wait.
fn demo_ordering() {
    let done = Arc::new(Semaphore::new(0));
    println!("[2] parent: begin");
    let d = Arc::clone(&done);
    let child = thread::spawn(move || {
        println!("[2] child");
        d.post();
    });
    done.wait(); // child가 먼저 post했든 나중에 했든 동작한다(값이 기억된다)
    println!("[2] parent: end");
    child.join().unwrap();
}

// 3) bounded buffer: empty(빈 칸 수, 초기 MAX), full(찬 칸 수, 초기 0), 버퍼 자체는 Mutex.
//    순서가 중요하다: 세마포어를 먼저 기다리고 **그다음** 락을 잡는다(반대로 하면 deadlock, 문제 q03).
fn demo_bounded_buffer() {
    const MAX: i64 = 3;
    let empty = Arc::new(Semaphore::new(MAX));
    let full = Arc::new(Semaphore::new(0));
    let buf = Arc::new(Mutex::new(VecDeque::<u32>::new()));

    let (e, f, b) = (Arc::clone(&empty), Arc::clone(&full), Arc::clone(&buf));
    let consumer = thread::spawn(move || {
        let mut sum = 0u32;
        for _ in 0..10 {
            f.wait();
            let v: u32 = b.lock().unwrap().pop_front().unwrap();
            e.post();
            sum += v;
        }
        sum
    });

    for i in 1..=10u32 {
        empty.wait();
        buf.lock().unwrap().push_back(i);
        full.post();
    }
    println!("[3] bounded buffer: sum={}", consumer.join().unwrap());
}

// 4) reader-writer lock (그림 31.13). 첫 reader가 writelock을 잡고 마지막 reader가 놓는다.
//    reader가 계속 들어오면 writer가 굶을 수 있다(writer starvation).
pub struct RwSem {
    readers: Mutex<usize>,
    writelock: Semaphore,
}

impl RwSem {
    pub fn new() -> Self {
        RwSem {
            readers: Mutex::new(0),
            writelock: Semaphore::new(1),
        }
    }
    pub fn acquire_read(&self) {
        let mut r = self.readers.lock().unwrap();
        *r += 1;
        if *r == 1 {
            self.writelock.wait();
        }
    }
    pub fn release_read(&self) {
        let mut r = self.readers.lock().unwrap();
        *r -= 1;
        if *r == 0 {
            self.writelock.post();
        }
    }
    pub fn acquire_write(&self) {
        self.writelock.wait();
    }
    pub fn release_write(&self) {
        self.writelock.post();
    }
}

fn demo_rwlock() {
    let rw = Arc::new(RwSem::new());
    let value = Arc::new(AtomicU64::new(0));
    let mut hs = Vec::new();
    for _ in 0..2 {
        let (rw, value) = (Arc::clone(&rw), Arc::clone(&value));
        hs.push(thread::spawn(move || {
            for _ in 0..1000 {
                rw.acquire_write();
                let v = value.load(Ordering::Relaxed);
                value.store(v + 1, Ordering::Relaxed);
                rw.release_write();
            }
        }));
    }
    for _ in 0..2 {
        let (rw, value) = (Arc::clone(&rw), Arc::clone(&value));
        hs.push(thread::spawn(move || {
            for _ in 0..1000 {
                rw.acquire_read();
                let _ = value.load(Ordering::Relaxed); // 읽기는 여러 reader가 동시에
                rw.release_read();
            }
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    println!("[4] rwlock: value={}", value.load(Ordering::SeqCst));
}

fn main() {
    demo_binary_semaphore();
    demo_ordering();
    demo_bounded_buffer();
    demo_rwlock();
}
