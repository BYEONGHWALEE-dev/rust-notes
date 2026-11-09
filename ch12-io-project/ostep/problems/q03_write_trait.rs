// 문제 q03 — 유형: 컴파일될까? | 난이도: ★☆☆ | OSTEP 39.3–39.4 open 플래그 / Rust 12장 + 10.2 트레이트
// 질문:
//   (1) 이 코드는 컴파일될까? 안 된다면 어느 줄에서 어떤 에러(E번호)이고, 컴파일러는 무엇을 제안하나?
//   (2) 제안대로 고친 뒤, q03.txt가 이미 있는 상태에서 실행하면 어떻게 되나? C의 어떤 open 플래그 문제와 같나?
//   (3) 파일 끝에 덧붙이도록 고쳐라 (힌트: OpenOptions, O_APPEND).
// 확인: rustc --edition 2021 q03_write_trait.rs && echo old > q03.txt && ./q03_write_trait
use std::fs::File;

fn main() -> std::io::Result<()> {
    let mut f = File::open("q03.txt")?;
    f.write_all(b"hello\n")?;
    Ok(())
}
