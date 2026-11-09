// 문제 q05 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 2 추리 게임 > Result 타입으로 잠재적 실패 다루기
// 질문: (1) 이 코드는 컴파일될까? 컴파일러는 무엇을 알려 줄까?
//       (2) C로 char name[8]; scanf("%s", name); 처럼 짜고 20글자 이름을 입력하면 무슨 일이 생기나?
//       (3) 이 Rust 코드에 20글자 이름을 입력하면 어떻게 되나? 왜 그런가?
use std::io;

fn main() {
    let mut name = String::new();

    io::stdin().read_line(&mut name);

    println!("Hello, {}!", name.trim());
}
