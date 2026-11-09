// OSTEP 5장 전체에 깔린 C 관례: 시스템 콜은 실패하면 -1을 돌려주고 원인은 errno에 둔다.
// Rust std는 같은 정보를 io::Result<T> = Result<T, io::Error> 하나로 돌려준다.
//   C 반환값 -1 + errno  ↔  Err(io::Error)  (raw_os_error()가 errno 번호, kind()가 분류)
//   C 정상 반환값        ↔  Ok(T)
// 실행: cargo run   (Unix 전용: PermissionsExt. root로 실행하면 "mode 000"도 성공한다)

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;

// C로 쓰면:
//   int fd = open(path, O_RDONLY); if (fd < 0) return -1;
//   ssize_t n = read(fd, buf, sizeof buf); if (n < 0) { close(fd); return -1; }
// Rust는 ?가 "if (rc < 0) return -1;"을 대신하고, File은 drop될 때 close된다.
fn first_line(path: &str) -> io::Result<String> {
    let f = File::open(path)?;
    let mut line = String::new();
    BufReader::new(f).read_line(&mut line)?;
    Ok(line.trim_end().to_string())
}

fn show(label: &str, r: io::Result<String>) {
    match r {
        Ok(s) => println!("{label}: Ok({s:?})"),
        Err(e) => println!(
            "{label}: Err kind={:?} errno={:?} \"{e}\"",
            e.kind(),
            e.raw_os_error()
        ),
    }
}

fn main() -> io::Result<()> {
    let ok = "errno_demo_ok.txt";
    fs::write(ok, "first\nsecond\n")?;
    show("readable", first_line(ok));

    show("missing", first_line("errno_demo_missing.txt"));

    let locked = "errno_demo_locked.txt";
    fs::write(locked, "secret\n")?;
    fs::set_permissions(locked, fs::Permissions::from_mode(0o000))?;
    show("mode 000", first_line(locked));

    // unlink는 파일 자신의 권한이 아니라 디렉토리 쓰기 권한을 본다. 그래서 mode 000 파일도 지워진다.
    fs::remove_file(ok)?;
    fs::remove_file(locked)?;

    // errno 번호에서 직접 io::Error를 만들 수도 있다 (C: strerror(2))
    let e = io::Error::from_raw_os_error(2);
    println!("from_raw_os_error(2): kind={:?} \"{e}\"", e.kind());
    Ok(())
}
