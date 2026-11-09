// 문제 q04 — 유형: 출력 예측 | 난이도: ★★☆ | OSTEP 31.6 The Dining Philosophers
// 포크는 Mutex<()>(= 이진 세마포어)로 표현했다. 철학자 4만 포크를 반대 순서로 집는다.
// 질문: (1) 출력 여섯 줄을 정확히 적어라. 확정되는 이유는?
//       (2) `if p == 4` 분기를 지우고 모두 (left, right) 순서로 집게 하면 출력은? 항상 같을까?
//       (3) 철학자 4 대신 철학자 2만 반대로 집어도 deadlock이 없을까?
// 확인: rustc --edition 2021 q04_philosophers_output.rs && ./q04_philosophers_output
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let forks: Arc<Vec<Mutex<()>>> = Arc::new((0..5).map(|_| Mutex::new(())).collect());
    let mut hs = Vec::new();
    for p in 0..5 {
        let forks = Arc::clone(&forks);
        hs.push(thread::spawn(move || {
            let (left, right) = (p, (p + 1) % 5);
            let (first, second) = if p == 4 { (right, left) } else { (left, right) };
            let mut meals = 0;
            for _ in 0..3 {
                let _a = forks[first].lock().unwrap();
                let _b = forks[second].lock().unwrap();
                meals += 1;
            }
            (p, meals)
        }));
    }
    let mut total = 0;
    for h in hs {
        let (p, meals) = h.join().unwrap();
        println!("philosopher {} ate {} times", p, meals);
        total += meals;
    }
    println!("total meals = {}", total);
}
