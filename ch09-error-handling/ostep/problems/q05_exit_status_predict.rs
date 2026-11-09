// 문제 q05 — 유형: 출력 예측 | 난이도: ★★☆ | OSTEP 5.2 wait(), 5.5 signal / Rust 9.2 Result
// 질문: 이 프로그램이 출력하는 네 줄을 예측하라. (Unix, sh 사용)
//   - 셋째 줄: 없는 프로그램을 돌리면 status()는 Ok인가 Err인가?
//   - 넷째 줄: "err"는 화면에 찍히나?
// 확인: rustc --edition 2021 q05_exit_status_predict.rs && ./q05_exit_status_predict
use std::process::Command;

fn main() -> std::io::Result<()> {
    let a = Command::new("sh").args(["-c", "exit 3"]).status()?;
    println!("{} {:?}", a.success(), a.code());

    let b = Command::new("sh").args(["-c", "kill -9 $$"]).status()?;
    println!("{} {:?}", b.success(), b.code());

    let c = Command::new("no-such-program-xyz").status();
    println!("{}", c.is_err());

    let d = Command::new("sh")
        .args(["-c", "echo out; echo err 1>&2; exit 0"])
        .output()?;
    println!("{:?} {:?}", String::from_utf8_lossy(&d.stdout), d.status.code());
    Ok(())
}
