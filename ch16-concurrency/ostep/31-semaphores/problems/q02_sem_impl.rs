// 문제 q02 — 유형: 구현 | 난이도: ★★☆ | OSTEP 31.7 How To Implement Semaphores
// std에는 semaphore가 없다. Mutex<i64> + Condvar로 만들어라(값은 음수로 내려가지 않는 Zemaphore 방식).
// 질문: (1) wait/post의 todo!()를 채워라.
//       (2) 채운 뒤 출력 네 줄은? (순서가 확정되는 이유도 적어라)
//       (3) post에서 notify_one 대신 아무것도 안 하면 어떻게 되나?
// 확인: rustc --edition 2021 q02_sem_impl.rs   (채우기 전에도 컴파일된다. 실행하면 todo!()에서 panic)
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

    pub fn wait(&self) {
        let _ = (&self.value, &self.cond); // 채운 뒤 지워도 된다(unused 경고 방지용)
        todo!("값이 0보다 클 때까지 기다린 뒤 1 줄인다")
    }

    pub fn post(&self) {
        todo!("값을 1 늘리고 기다리는 스레드 하나를 깨운다")
    }
}

fn main() {
    // 순서 맞추기: ping이 먼저, pong이 나중
    let ping_done = Arc::new(Semaphore::new(0));
    let s = Arc::clone(&ping_done);
    let pong = thread::spawn(move || {
        s.wait();
        println!("pong");
    });
    println!("ping");
    ping_done.post();
    pong.join().unwrap();

    // 이진 세마포어 = 락: 동시에 하나만 들어온다
    let lock = Arc::new(Semaphore::new(1));
    let inside = Arc::new(Mutex::new((0u32, 0u32))); // (현재 안에 있는 수, 관찰된 최대)
    let mut hs = Vec::new();
    for _ in 0..4 {
        let (lock, inside) = (Arc::clone(&lock), Arc::clone(&inside));
        hs.push(thread::spawn(move || {
            for _ in 0..1000 {
                lock.wait();
                {
                    let mut g = inside.lock().unwrap();
                    g.0 += 1;
                    if g.0 > g.1 {
                        g.1 = g.0;
                    }
                }
                thread::yield_now(); // critical section 안에서 일부러 양보
                inside.lock().unwrap().0 -= 1;
                lock.post();
            }
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    let g = inside.lock().unwrap();
    println!("now inside = {}", g.0);
    println!("max inside = {}", g.1);
}
