// OSTEP 29.1 Concurrent Counters — Scalable Counting (approximate counter, 그림 29.4~29.5)
// CPU(여기서는 스레드)마다 지역 카운터 + 락, 전역 카운터 + 락 하나.
// 지역 카운터가 threshold S에 닿을 때만 전역으로 옮긴다 → 전역 락 경쟁이 S배 줄어든다.
// 대가: get()은 정확하지 않다(지역에 남은 값만큼 모자란다).
//
// 실행: cargo run --release
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

pub struct ApproxCounter {
    global: Mutex<i64>,
    locals: Vec<Mutex<i64>>,
    threshold: i64,
}

impl ApproxCounter {
    pub fn new(cpus: usize, threshold: i64) -> Self {
        let mut locals = Vec::with_capacity(cpus);
        for _ in 0..cpus {
            locals.push(Mutex::new(0));
        }
        ApproxCounter {
            global: Mutex::new(0),
            locals,
            threshold,
        }
    }

    pub fn update(&self, cpu: usize, amt: i64) {
        // 락 순서: 항상 local → global. 모든 메서드가 같은 순서를 지켜 deadlock을 피한다(32장).
        let mut local = self.locals[cpu].lock().unwrap();
        *local += amt;
        if *local >= self.threshold {
            let mut global = self.global.lock().unwrap();
            *global += *local;
            *local = 0;
        }
    }

    pub fn get(&self) -> i64 {
        let g = self.global.lock().unwrap();
        *g
    }

    // 지역에 남은 값을 모두 전역으로 옮긴 뒤 정확한 값을 돌려준다.
    pub fn flush(&self) -> i64 {
        for l in &self.locals {
            let mut local = l.lock().unwrap();
            let mut global = self.global.lock().unwrap();
            *global += *local;
            *local = 0;
        }
        self.get()
    }
}

const THREADS: usize = 4;
const LOOPS: i64 = 1_000_000;

fn main() {
    // 1) 정확한 카운터: 전역 락 하나를 모두가 잡는다
    let precise = Arc::new(Mutex::new(0i64));
    let t = Instant::now();
    let mut hs = Vec::new();
    for _ in 0..THREADS {
        let c = Arc::clone(&precise);
        hs.push(thread::spawn(move || {
            for _ in 0..LOOPS {
                *c.lock().unwrap() += 1;
            }
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    let precise_ms = t.elapsed().as_millis();
    let precise_val = *precise.lock().unwrap();
    println!("precise: value={}", precise_val);

    // 2) approximate counter, S = 1024
    let approx = Arc::new(ApproxCounter::new(THREADS, 1024));
    let t = Instant::now();
    let mut hs = Vec::new();
    for cpu in 0..THREADS {
        let c = Arc::clone(&approx);
        hs.push(thread::spawn(move || {
            for _ in 0..LOOPS {
                c.update(cpu, 1);
            }
        }));
    }
    for h in hs {
        h.join().unwrap();
    }
    let approx_ms = t.elapsed().as_millis();
    println!("approx : get() before flush={}", approx.get());
    println!("approx : flush()={}", approx.flush());

    // 시간은 기계·실행마다 다르다
    println!("time(ms): precise={} approx={}", precise_ms, approx_ms);
}
