// 문제 q02 — 유형: 출력 예측 | 난이도: ★☆☆ | OSTEP 27.2 Thread Completion ↔ Rust 16.1 JoinHandle
// 질문: (1) 출력을 정확히 적어라. 실행할 때마다 같을까?
//       (2) 스레드 안에서 println!을 하면 출력 순서는 확정될까?
//       (3) C에서 같은 일을 하려면 pthread_join의 두 번째 인자로 무엇을 받아야 하고, 반환값은 어디에 둬야 하나?
// 확인: rustc --edition 2021 q02_join_values.rs && ./q02_join_values
use std::thread;

fn main() {
    let mut handles = Vec::new();
    for i in 1..=3 {
        handles.push(thread::spawn(move || {
            let v: Vec<u32> = (1..=i).collect();
            (i, v.iter().sum::<u32>())
        }));
    }

    let mut total = 0;
    for h in handles {
        let (i, s) = h.join().unwrap();
        println!("t{} -> {}", i, s);
        total += s;
    }
    println!("total = {}", total);
}
