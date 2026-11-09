// OSTEP 39.4 file descriptor와 open file table. 5장 Homework 질문 2(fork 후 같은 fd에 쓰기)와 같은 원리
// C 대응 예제: ../c/dup_offset.c
// 실행: cargo run
//
// File::open을 두 번 → open file table 항목 두 개 → offset이 따로 움직인다.
// File::try_clone → 내부적으로 dup(2)(정확히는 F_DUPFD_CLOEXEC) → 같은 항목을 공유 → offset도 공유한다.
// 그래서 &mut File 하나만 offset을 바꾸는 것 같아도, 복제본이 있으면 다른 File 값의 위치도 바뀐다.

use std::fs::{self, File};
use std::io::{self, Read, Seek};

fn read2(label: &str, f: &mut File) -> io::Result<()> {
    let mut buf = [0u8; 2];
    f.read_exact(&mut buf)?;
    let pos = f.stream_position()?; // lseek(fd, 0, SEEK_CUR)
    println!("{label:<8} read {:?} -> offset now {pos}", String::from_utf8_lossy(&buf));
    Ok(())
}

fn main() -> io::Result<()> {
    fs::write("dup_demo.txt", "abcdef")?;

    let mut a = File::open("dup_demo.txt")?;
    let mut b = File::open("dup_demo.txt")?;
    read2("open#1", &mut a)?;
    read2("open#2", &mut b)?; // 따로 열었으니 처음부터
    let mut c = a.try_clone()?;
    read2("clone", &mut c)?; // a의 offset(2)을 공유
    read2("open#1", &mut a)?; // c가 옮긴 offset(4)에서

    fs::remove_file("dup_demo.txt")?;
    Ok(())
}
