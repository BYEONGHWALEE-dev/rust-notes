// 문제 q02 — 유형: 출력 예측 | 난이도: ★★★ | 관련 절: 18.3 명명된 변수 매칭 / 다중 패턴 / 매치 가드
// 질문: 이 프로그램은 무엇을 출력할까? (7줄)
fn classify(n: i32, limit: i32) -> &'static str {
    match n {
        0 => "zero",
        1 | 2 if limit > 5 => "small",
        x if x < 0 => "negative",
        3..=9 => "single digit",
        limit => "other",
    }
}

fn main() {
    println!("{}", classify(0, 0));
    println!("{}", classify(2, 3));
    println!("{}", classify(2, 10));
    println!("{}", classify(-3, 0));
    println!("{}", classify(7, 7));
    println!("{}", classify(42, 0));
    println!("{}", classify(42, 42));
}
