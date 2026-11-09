// 문제 q06 — 유형: 구현 | 난이도: ★★★ | OSTEP 5.4 (pipe), 5장 Homework 질문 8
// 질문: `first[0] first[1..] | second[0] second[1..]` 파이프라인을 돌리고 second의 stdout을 문자열로 돌려주는 함수를 채워라.
//   - fork/pipe/dup2 대신 Command, Stdio::piped(), Stdio::from(ChildStdout)를 쓴다.
//   - 어느 프로그램이든 spawn에 실패하면 Err(io::Error)를 ?로 올린다(panic 금지).
//   - 두 자식을 모두 wait해서 좀비(zombie)를 남기지 않는다.
//   - first나 second가 빈 슬라이스면 io::ErrorKind::InvalidInput 에러를 돌려준다.
// 확인: rustc --edition 2021 q06_pipeline.rs && ./q06_pipeline   ("ok"가 나오면 통과)
use std::io;
use std::process::{Command, Stdio};

fn pipeline(first: &[&str], second: &[&str]) -> io::Result<String> {
    let _ = (first, second, Command::new("true"), Stdio::null());
    todo!()
}

fn main() {
    let out = pipeline(&["echo", "one two three"], &["wc", "-w"]).unwrap();
    assert_eq!(out.trim(), "3");

    let out = pipeline(&["printf", "b\\na\\nc\\n"], &["sort"]).unwrap();
    assert_eq!(out, "a\nb\nc\n");

    let err = pipeline(&["no-such-program-xyz"], &["wc", "-l"]).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::NotFound);

    let err = pipeline(&[], &["wc"]).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
    println!("ok");
}
