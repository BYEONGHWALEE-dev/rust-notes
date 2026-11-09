// 문제 q03 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 16.2 메시지 패싱을 사용하여 스레드 간 데이터 전송하기
// 질문: 이 프로그램은 무엇을 출력할까? 프로그램은 끝나는가, 아니면 어딘가에서 멈추는가?
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    let tx2 = tx.clone();

    let first = thread::spawn(move || {
        for i in 1..=3 {
            tx.send(i).unwrap();
        }
    });
    first.join().unwrap();

    let second = thread::spawn(move || {
        for i in [10, 20] {
            tx2.send(i * 2).unwrap();
        }
    });
    second.join().unwrap();

    let received: Vec<i32> = rx.iter().collect();
    println!("{:?}", received);
    println!("sum = {}", received.iter().sum::<i32>());
}
