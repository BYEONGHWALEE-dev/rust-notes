// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | 관련 절: 1.2 Hello, World!
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
// 여기서 println 은 함수가 아니라 매크로임
// Rust에서 println!은 매크로로 사용되고 알아서 다른 코드로 전환됨.
// println 을 사용시 Function Not Found Error 발생
fn main() {
    println!("Hello World")
}