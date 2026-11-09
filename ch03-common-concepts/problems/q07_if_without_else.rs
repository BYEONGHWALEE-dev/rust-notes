// 문제 q07 — 유형: 컴파일될까? | 난이도: ★★☆ | 관련 절: 3.5 제어 흐름 > let 구문에서 if 사용하기
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" };
    println!("{n} is {kind}");
}
