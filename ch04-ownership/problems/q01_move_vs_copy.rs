// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | 관련 절: 4.1 소유권이 뭔가요?
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
fn main() {
    let n1 = 5;
    let n2 = n1;
    println!("{n1} {n2}");

    let s1 = String::from("hi");
    let s2 = s1;
    println!("{s2}");
    println!("{s1}");
}
