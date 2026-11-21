// 문제 q05 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 1.2 Hello, World! (매크로)
// 질문: 이 코드는 컴파일될까? 같은 일을 C에서 printf("Hello, %s and %s!\n", "Ferris"); 로 쓰면
//       어떤 문제가 생기는가? Rust는 그 문제를 언제, 어떻게 막는가?
fn main() {
    let a = "Ferris";
    let b = "Chris";

    println!("Hello, {a} and {b}!");
}
