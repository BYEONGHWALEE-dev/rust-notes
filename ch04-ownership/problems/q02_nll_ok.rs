// 문제 q02 — 유형: 컴파일될까? | 난이도: ★★☆ | 관련 절: 4.2 참조와 대여 > 가변 참조자
// 질문: 이 코드는 컴파일될까? 된다면 출력은? 안 된다면 몇 번째 줄에서 왜?
fn main() {
    let mut s = String::from("hello");

    let r1 = &s;
    let r2 = &s;
    println!("{r1} {r2}");

    let r3 = &mut s; // Write 가능한 참조자. 무조건 Read-Only 참조자가 존재해서는 안됨.
    r3.push_str(" world");
    println!("{r3}");

    println!("{s}");
}
