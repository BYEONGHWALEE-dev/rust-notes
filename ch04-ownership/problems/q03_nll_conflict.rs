// 문제 q03 — 유형: 컴파일될까? | 난이도: ★★☆ | 관련 절: 4.2 참조와 대여 > 가변 참조자
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜? 관련된 줄을 모두 짚어라.
fn main() {
    let mut s = String::from("hello");

    let r1 = &s;
    let r3 = &mut s;
    r3.push_str("!");

    println!("{r1}");
}
