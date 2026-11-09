// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | 관련 절: 16.4 Sync와 Send 트레이트를 이용한 확장 가능한 동시성
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
use std::rc::Rc;
use std::thread;

fn main() {
    let scores = Rc::new(vec![90, 85, 77]);
    let for_worker = Rc::clone(&scores);

    let handle = thread::spawn(move || {
        let total: i32 = for_worker.iter().sum();
        println!("total = {}", total);
    });

    handle.join().unwrap();
    println!("count = {}", Rc::strong_count(&scores));
}
