// OSTEP 5.4 Why? Motivating The API — 리다이렉션과 pipe를 Rust std로
// C 대응 예제: ../c/exec_redirect.c, ../c/pipe_two_children.c
// 실행: cargo run
//
// C에서는 fork와 exec 사이에서 자식이 직접 close/open/dup2를 한다.
// Rust의 Command는 "자식에게 줄 stdin/stdout/stderr"를 미리 Stdio 값으로 받아 두고,
// spawn 안에서 그 사이 작업(dup2 등)을 대신 해 준다.

use std::fs::{self, File};
use std::io;
use std::process::{Command, Stdio};

// 셸의 `echo hello from exec > path`
fn redirect_to_file(path: &str) -> io::Result<()> {
    let file = File::create(path)?; // C: open(path, O_CREAT|O_WRONLY|O_TRUNC, 0644)
    let status = Command::new("echo")
        .args(["hello", "from", "exec"])
        .stdout(Stdio::from(file)) // C: 자식에서 dup2(fd, 1)
        .status()?; // spawn + wait
    println!("echo {status}");
    let contents = fs::read_to_string(path)?;
    print!("{path} contains: {contents}");
    fs::remove_file(path)?; // C: unlink(path)
    Ok(())
}

// 셸의 `echo one two three | wc -w`
fn pipe_echo_wc() -> io::Result<String> {
    let mut writer = Command::new("echo")
        .args(["one", "two", "three"])
        .stdout(Stdio::piped()) // C: pipe(fds) 후 자식에서 dup2(fds[1], 1)
        .spawn()?;
    // piped()로 만들었으니 반드시 Some이다. None이면 이 코드의 버그라 panic이 맞다(9.3 panic!을 쓸 때).
    let pipe_read_end = writer.stdout.take().expect("stdout was piped");
    let reader = Command::new("wc")
        .arg("-w")
        .stdin(Stdio::from(pipe_read_end)) // C: 자식에서 dup2(fds[0], 0)
        .stdout(Stdio::piped())
        .spawn()?;
    // 부모 쪽 pipe 끝은 Stdio 값이 drop될 때 닫힌다. C처럼 close를 잊어 wc가 EOF를 못 받는 일이 없다.
    let output = reader.wait_with_output()?;
    writer.wait()?;
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

// output()은 stdout/stderr를 모두 모아 온다. 실패 코드로 끝나도 Ok다.
fn failing_ls() -> io::Result<()> {
    let out = Command::new("ls").arg("/no/such/dir").output()?;
    println!(
        "ls success={} code={:?} stderr={:?}",
        out.status.success(),
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(())
}

fn main() -> io::Result<()> {
    redirect_to_file("redirect_demo.out")?;
    println!("pipe result: {}", pipe_echo_wc()?);
    failing_ls()?;
    Ok(())
}
