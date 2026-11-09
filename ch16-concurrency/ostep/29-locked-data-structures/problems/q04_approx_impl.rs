// 문제 q04 — 유형: 구현 | 난이도: ★★☆ | OSTEP 29.1 Scalable Counting
// 질문: (1) update와 flush의 todo!()를 채워라. 락 순서는 항상 "지역 → 전역"으로 한다.
//       (2) 채운 뒤 출력 두 줄은? (스레드 2개 × 10번, S = 4. join 뒤 출력이라 확정)
//       (3) update에서 전역 락을 먼저 잡고 지역 락을 나중에 잡도록 바꾸고, flush는 그대로 두면 무슨 위험이 있나?
// 확인: rustc --edition 2021 q04_approx_impl.rs   (채우기 전에도 컴파일된다. 실행하면 todo!()에서 panic)
use std::sync::{Arc, Mutex};
use std::thread;

pub struct ApproxCounter {
    global: Mutex<i64>,
    locals: Vec<Mutex<i64>>,
    threshold: i64,
}

impl ApproxCounter {
    pub fn new(cpus: usize, threshold: i64) -> Self {
        ApproxCounter {
            global: Mutex::new(0),
            locals: (0..cpus).map(|_| Mutex::new(0)).collect(),
            threshold,
        }
    }

    pub fn update(&self, cpu: usize, amt: i64) {
        let _ = (cpu, amt, self.threshold); // 채운 뒤 지워도 된다(unused 경고 방지용)
        todo!("locals[cpu]에 amt를 더하고, threshold 이상이면 global로 옮기고 지역을 0으로")
    }

    pub fn get(&self) -> i64 {
        let g = self.global.lock().unwrap();
        *g
    }

    pub fn flush(&self) -> i64 {
        todo!("모든 지역 값을 global로 옮기고 get()을 반환")
    }
}

fn main() {
    let c = Arc::new(ApproxCounter::new(2, 4));
    let mut hs = Vec::new();
    for cpu in 0..2 {
        let c = Arc::clone(&c);
        hs.push(thread::spawn(move || {
            for _ in 0..10 {
                c.update(cpu, 1);
            }
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    println!("before flush = {}", c.get());
    println!("after flush = {}", c.flush());
}
