// 문제 q02 — 유형: 고쳐 보세요 | 난이도: ★★☆ | OSTEP 30.2 Mesa semantics ↔ std::sync::Condvar
// 칸 하나짜리 슬롯. put은 비어 있을 때만, take는 차 있을 때만 진행해야 한다.
// 질문: (1) 컴파일될까? (2) 무엇이 잘못됐나? 실행하면 어떤 일이 일어날 수 있나? (출력은 확정되지 않는다)
//       (3) while로 고쳐라. wait_while을 쓴 버전도 써라.
//       (4) Rust Condvar 문서는 "spurious wakeup"을 경고한다. 그것이 무엇이고 이 버그와 어떤 관계인가?
// 확인: rustc --edition 2021 q02_if_condvar.rs
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

struct Slot {
    value: Mutex<Option<u32>>,
    cv: Condvar,
}

impl Slot {
    fn put(&self, v: u32) {
        let mut g = self.value.lock().unwrap();
        if g.is_some() {
            g = self.cv.wait(g).unwrap();
        }
        assert!(g.is_none(), "full slot에 put");
        *g = Some(v);
        self.cv.notify_one();
    }

    fn take(&self) -> u32 {
        let mut g = self.value.lock().unwrap();
        if g.is_none() {
            g = self.cv.wait(g).unwrap();
        }
        let v = g.take().expect("empty slot에서 take");
        self.cv.notify_one();
        v
    }
}

fn main() {
    let slot = Arc::new(Slot {
        value: Mutex::new(None),
        cv: Condvar::new(),
    });

    let mut consumers = Vec::new();
    for _ in 0..2 {
        let slot = Arc::clone(&slot);
        consumers.push(thread::spawn(move || {
            let mut sum = 0u64;
            for _ in 0..50_000 {
                sum += slot.take() as u64;
            }
            sum
        }));
    }
    for i in 0..100_000 {
        slot.put(i);
    }
    let total: u64 = consumers.into_iter().map(|h| h.join().unwrap()).sum();
    println!("total = {}", total);
}
