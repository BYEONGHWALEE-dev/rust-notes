// OSTEP 31.6 The Dining Philosophers (그림 31.14~31.16)
// 철학자 5명, 포크 5개(각각 초기값 1인 semaphore). 철학자 p의 왼쪽 포크는 p, 오른쪽은 (p+1)%5.
//   naive  : 모두 왼쪽 → 오른쪽 순서로 집는다. 다섯 명이 동시에 왼쪽을 집으면 모두 오른쪽을 기다리며 멈춘다(deadlock).
//   (기본) : 마지막 철학자(4)만 오른쪽 → 왼쪽으로 집는다(Dijkstra의 해법). cycle이 끊어져 deadlock이 없다.
//
// 실행: cargo run --release            → 끝난다
//       cargo run --release -- naive   → 거의 매번 멈춘다(Ctrl-C로 종료)
use std::env;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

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
        let mut v = self
            .cond
            .wait_while(self.value.lock().unwrap(), |v| *v <= 0)
            .unwrap();
        *v -= 1;
    }
    pub fn post(&self) {
        let mut v = self.value.lock().unwrap();
        *v += 1;
        self.cond.notify_one();
    }
}

const N: usize = 5;
const ROUNDS: u32 = 100;

fn main() {
    let naive = env::args().nth(1).as_deref() == Some("naive");
    let forks: Arc<Vec<Semaphore>> = Arc::new((0..N).map(|_| Semaphore::new(1)).collect());

    let mut hs = Vec::new();
    for p in 0..N {
        let forks = Arc::clone(&forks);
        hs.push(thread::spawn(move || {
            let (left, right) = (p, (p + 1) % N);
            let (first, second) = if !naive && p == N - 1 {
                (right, left)
            } else {
                (left, right)
            };
            let mut meals = 0;
            for round in 0..ROUNDS {
                forks[first].wait();
                if round == 0 {
                    // 첫 끼에서 "첫 포크를 집은 직후 문맥 전환"을 흉내 내 모두가 첫 포크를 쥔 상태를 만든다
                    thread::sleep(Duration::from_millis(50));
                }
                forks[second].wait();
                meals += 1; // eat
                forks[second].post();
                forks[first].post();
            }
            meals
        }));
    }

    let mut total = 0;
    for (p, h) in hs.into_iter().enumerate() {
        let meals = h.join().unwrap();
        println!("philosopher {} ate {} times", p, meals);
        total += meals;
    }
    println!("total meals = {}", total);
}
