// 문제 q02 — 유형: 출력 예측 | 난이도: ★★☆ | OSTEP 39.9 Removing Files, 39.13 Hard Links
// 질문: 이 프로그램이 출력하는 네 줄을 예측하라. (Unix)
//   - 이름 두 개를 모두 remove_file(unlink)한 뒤에도 열린 File로 읽을 수 있나?
//   - 그때 nlink는?
//   (생각해 볼 것) 그렇다면 디스크 공간은 언제 실제로 해제되나?
// 확인: rustc --edition 2021 q02_links_predict.rs && ./q02_links_predict
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::fs::MetadataExt;

fn main() -> std::io::Result<()> {
    fs::write("q02_a.txt", "data")?;
    fs::hard_link("q02_a.txt", "q02_b.txt")?;
    println!("1: {}", fs::metadata("q02_a.txt")?.nlink());

    let mut f = File::open("q02_b.txt")?;
    fs::remove_file("q02_a.txt")?;
    fs::remove_file("q02_b.txt")?;
    println!("2: {}", fs::metadata("q02_b.txt").is_err());
    println!("3: {}", f.metadata()?.nlink());

    let mut s = String::new();
    f.read_to_string(&mut s)?;
    println!("4: {s}");
    Ok(())
}
