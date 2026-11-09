// 문제 q08 — 유형: 출력 예측 | 난이도: ★★★ | 관련 절: 16.1 스레드 (join 핸들) / 13.2 반복자
// 질문: (1) 이 프로그램은 무엇을 출력할까?
//       (2) 블록 A와 블록 B는 각각 대략 몇 ms가 걸릴까? 둘 중 실제로 스레드들이 동시에 도는 쪽은?
use std::thread;
use std::time::Duration;

fn slow_square(i: u64) -> u64 {
    thread::sleep(Duration::from_millis(100));
    i * i
}

fn main() {
    // 블록 A
    let a: Vec<u64> = (1..=4)
        .map(|i| thread::spawn(move || slow_square(i)))
        .map(|handle| handle.join().unwrap())
        .collect();
    println!("{:?}", a);

    // 블록 B
    let handles: Vec<_> = (1..=4)
        .map(|i| thread::spawn(move || slow_square(i)))
        .collect();
    let b: Vec<u64> = handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .collect();
    println!("{:?}", b);
}
