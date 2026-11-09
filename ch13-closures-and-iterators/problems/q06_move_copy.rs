// 문제 q06 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 13.1 클로저: 자신의 환경을 캡처하는 익명 함수
// 실행: rustc --edition 2021 q06_move_copy.rs && ./q06_move_copy
// 질문: 출력을 순서대로 모두 적어 보라.

fn main() {
    let mut count = 0;

    let mut inc = move || {
        count += 1;
        println!("inside: {count}");
    };

    inc();
    inc();
    println!("outside: {count}");

    let name = String::from("hi");
    let len = move || name.len();
    println!("{}", len());
    println!("{}", len());
}
