// OSTEP 39.3–39.13을 Rust std로: File::create/open, Read/Write/Seek, fs::metadata, hard_link, remove_file, read_dir
// C 대응 예제: ../c/fs_basics.c
// 실행: cargo run   (Unix 전용: MetadataExt로 inode 번호와 링크 수를 읽는다)
//
// 시스템 콜 대응:
//   File::create       → open(path, O_CREAT|O_WRONLY|O_TRUNC, 0666 & ~umask)
//   File::open         → open(path, O_RDONLY)
//   drop(File)         → close(fd)   (스코프가 끝나면 자동)
//   read / write_all   → read(2) / write(2) 반복
//   seek               → lseek(2)
//   fs::metadata       → stat(2)
//   fs::hard_link      → link(2),  fs::remove_file → unlink(2)
//   fs::create_dir     → mkdir(2), fs::remove_dir  → rmdir(2), fs::read_dir → opendir/readdir

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::MetadataExt;

fn show_meta(path: &str) -> io::Result<()> {
    let m = fs::metadata(path)?;
    println!("  metadata {path}: len={} nlink={} ino={}", m.len(), m.nlink(), m.ino());
    Ok(())
}

fn main() -> io::Result<()> {
    // 39.3–39.4 만들고 쓰기
    let mut f = File::create("fsb_a.txt")?;
    f.write_all(b"hello world\n")?;
    drop(f); // 여기서 close. 명시하지 않아도 main 끝에서 닫히지만, 아래에서 다시 열기 전에 닫아 둔다

    // 39.4–39.5 읽기와 offset
    let mut f = File::open("fsb_a.txt")?;
    let mut buf = [0u8; 5];
    f.read_exact(&mut buf)?;
    println!("read 5 -> {:?}", String::from_utf8_lossy(&buf));
    let pos = f.seek(SeekFrom::Start(6))?;
    let mut rest = String::new();
    let n = f.read_to_string(&mut rest)?;
    println!("seek 6 -> {pos}, read_to_string -> {n} bytes {rest:?}");
    let n = f.read(&mut buf)?;
    println!("read at EOF -> {n}"); // C의 read가 0을 돌려주는 것과 같다: Ok(0) = EOF
    drop(f);

    // 39.8 stat, 39.13 하드 링크
    show_meta("fsb_a.txt")?;
    fs::hard_link("fsb_a.txt", "fsb_b.txt")?;
    println!("hard_link fsb_a.txt fsb_b.txt");
    show_meta("fsb_a.txt")?;
    fs::remove_file("fsb_a.txt")?;
    println!("remove_file fsb_a.txt");
    show_meta("fsb_b.txt")?;
    println!("  fsb_b.txt still reads {:?}", fs::read_to_string("fsb_b.txt")?);
    fs::remove_file("fsb_b.txt")?;

    // 39.10–39.12 디렉토리
    fs::create_dir("fsb_dir")?;
    File::create("fsb_dir/y")?;
    File::create("fsb_dir/x")?;
    match fs::remove_dir("fsb_dir") {
        Ok(()) => println!("remove_dir non-empty -> Ok (예상 밖)"),
        Err(e) => println!("remove_dir non-empty -> Err: {e}"),
    }
    let mut names = Vec::new();
    for entry in fs::read_dir("fsb_dir")? {
        // read_dir는 "."과 ".."을 주지 않는다. 각 항목도 io::Result다(읽다가 실패할 수 있다)
        names.push(entry?.file_name().to_string_lossy().to_string());
    }
    names.sort(); // readdir 순서는 파일 시스템이 정한다. 비교하려고 정렬한다
    println!("read_dir fsb_dir -> {names:?}");
    fs::remove_file("fsb_dir/x")?;
    fs::remove_file("fsb_dir/y")?;
    fs::remove_dir("fsb_dir")?;
    println!("remove_dir empty -> Ok");
    Ok(())
}
