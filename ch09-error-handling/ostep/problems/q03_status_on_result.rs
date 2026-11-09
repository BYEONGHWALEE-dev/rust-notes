// 문제 q03 — 유형: 컴파일될까? | 난이도: ★☆☆ | OSTEP 5.2 wait() / Rust 9.2 Result로 복구 가능한 에러 처리하기
// 질문: 자식 프로세스를 돌리고 성공했는지 본다. 이 코드는 컴파일될까?
//   안 된다면 몇 번째 줄에서 어떤 에러(E번호)인가? C의 wait(&status)와 비교해 Rust가 무엇을 강제하는지 설명하라.
// 확인: rustc --edition 2021 q03_status_on_result.rs
use std::process::Command;

fn main() {
    let status = Command::new("ls").status();
    if status.success() {
        println!("ls ok");
    }
}
