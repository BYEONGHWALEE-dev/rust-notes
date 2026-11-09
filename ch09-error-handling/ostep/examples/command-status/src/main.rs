// OSTEP 5.1 fork() / 5.2 wait() / 5.3 exec() 를 Rust std로: Command::spawn + Child::wait
// C 대응 예제: ../c/fork_wait.c, ../c/exec_redirect.c
// 실행: cargo run   (Unix 전용: ExitStatusExt를 쓴다)
//
// 에러가 두 층이라는 점을 본다.
//   1) 프로세스를 만들거나 exec하지 못함   → spawn()이 Err(io::Error)   (C: fork/exec가 -1, errno)
//   2) 프로세스는 돌았지만 실패 코드로 끝남 → Ok(ExitStatus)인데 success()가 false (C: WEXITSTATUS != 0)

use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, ExitStatus};

fn describe(status: ExitStatus) -> String {
    match status.code() {
        Some(code) => format!("exited with code {code} (success={})", status.success()),
        // code()가 None이면 exit로 끝난 게 아니라 signal로 죽은 것이다 (C: WIFSIGNALED)
        None => match status.signal() {
            Some(sig) => format!("killed by signal {sig}"),
            None => String::from("unknown status"),
        },
    }
}

// C의 fork() + exec() + waitpid() 묶음. 어느 단계든 실패하면 ?가 io::Error를 호출자에게 올린다.
fn run(program: &str, args: &[&str]) -> io::Result<ExitStatus> {
    let mut child = Command::new(program).args(args).spawn()?;
    println!("  spawned {program} as pid {}", child.id());
    child.wait()
}

fn main() {
    let cases = [
        ("sh", vec!["-c", "exit 42"]),
        ("sh", vec!["-c", "kill -9 $$"]),
        ("no-such-program-xyz", vec![]),
    ];
    for (program, args) in cases {
        println!("run {program} {args:?}");
        match run(program, &args) {
            Ok(status) => println!("  -> {}", describe(status)),
            Err(e) => println!(
                "  -> spawn failed: kind={:?} raw_os_error={:?} msg=\"{e}\"",
                e.kind(),
                e.raw_os_error()
            ),
        }
    }
}
