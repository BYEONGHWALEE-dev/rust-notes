// 문제 q04 — 유형: 고쳐 보세요 | 난이도: ★★☆ | OSTEP 5.3 exec() / Rust 9.2 에러 전파하기(? 연산자)
// 질문: 파일의 단어 수를 `wc -w`로 세는 함수다.
//   (1) 컴파일 에러가 몇 개, 어느 줄에서 나는가? (E번호)
//   (2) 컴파일 에러를 고친 뒤에도 없는 파일을 넘기면 panic이 난다. 어디서, 왜? (wc가 실패하면 stdout에는 무엇이 오나)
//   (3) 두 문제를 모두 고쳐라. 시그니처의 에러 타입은 바꿔도 된다.
// 확인: rustc --edition 2021 q04_question_mark_conversion.rs && ./q04_question_mark_conversion
use std::io;
use std::process::Command;

fn word_count(path: &str) -> Result<usize, io::Error> {
    let out = Command::new("wc").arg("-w").arg(path).output()?;
    let text = String::from_utf8(out.stdout)?;
    let n = text.split_whitespace().next().unwrap().parse::<usize>()?;
    Ok(n)
}

fn main() {
    std::fs::write("q04_words.txt", "one two three\n").unwrap();
    println!("{:?}", word_count("q04_words.txt"));
    println!("{:?}", word_count("q04_missing.txt"));
    std::fs::remove_file("q04_words.txt").unwrap();
}
