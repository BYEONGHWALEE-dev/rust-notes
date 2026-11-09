// 문제 q05 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 4.1 소유권이 뭔가요? > 변수와 데이터 간 상호작용 방식
// 질문: 이 코드는 컴파일된다. 실행하면 무엇이 출력될까?
fn main() {
    let mut a = String::from("ab");
    let b = a.clone();
    a.push_str("c");
    let c = a;
    let a = String::from("x");

    let t = (1, 2);
    let u = t;

    println!("{a} {b} {c}");
    println!("{} {}", t.0, u.1);
}
