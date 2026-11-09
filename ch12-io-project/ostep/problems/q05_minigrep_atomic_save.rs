// 문제 q05 — 유형: 구현(연결 과제) | 난이도: ★★★ | OSTEP 39.6 fsync(), 39.7 rename() / Rust 12장 minigrep
// 질문: minigrep에 "검색 결과를 파일로 원자적으로 저장하기" 기능을 붙여라.
//   - 인자: <query> <file_path> [out_path]. out_path가 있으면 결과 줄들을 (줄마다 '\n') out_path에 저장하고, 없으면 stdout에 찍는다.
//   - 저장은 atomic_write로 한다: 같은 디렉토리의 임시 파일에 쓰기 → sync_all → rename → 디렉토리 sync_all.
//   - 실패하면 out_path의 기존 내용은 그대로여야 하고, 임시 파일이 남으면 안 된다.
//   - 에러는 ?로 호출자에게 올린다(12.3 run이 Result<(), Box<dyn Error>>를 돌려주는 것처럼).
// 채울 곳: atomic_write, run (todo!())
// 확인: rustc --edition 2021 q05_minigrep_atomic_save.rs && ./q05_minigrep_atomic_save   ("ok"가 나오면 통과)
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

pub struct Config {
    pub query: String,
    pub file_path: String,
    pub out_path: Option<String>,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }
        let out_path = if args.len() > 3 { Some(args[3].clone()) } else { None };
        Ok(Config {
            query: args[1].clone(),
            file_path: args[2].clone(),
            out_path,
        })
    }
}

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();
    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }
    results
}

pub fn atomic_write(path: &Path, data: &[u8]) -> io::Result<()> {
    let _ = (path, data);
    todo!()
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let _ = (config.query, config.file_path, config.out_path);
    todo!()
}

fn args(v: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for s in v {
        out.push(s.to_string());
    }
    out
}

fn main() {
    fs::write("q05_poem.txt", "I'm nobody! Who are you?\nAre you nobody, too?\nHow dreary to be somebody!\n").unwrap();
    fs::write("q05_out.txt", "old results\n").unwrap();

    // 1) 결과를 파일로 저장: 기존 내용이 통째로 바뀐다
    let config = Config::build(&args(&["minigrep", "nobody", "q05_poem.txt", "q05_out.txt"])).unwrap();
    run(config).unwrap();
    assert_eq!(fs::read_to_string("q05_out.txt").unwrap(), "I'm nobody! Who are you?\nAre you nobody, too?\n");
    assert!(!Path::new("q05_out.txt.tmp").exists());

    // 2) 입력 파일이 없으면 에러, 출력 파일은 그대로
    let config = Config::build(&args(&["minigrep", "x", "q05_missing.txt", "q05_out.txt"])).unwrap();
    assert!(run(config).is_err());
    assert_eq!(fs::read_to_string("q05_out.txt").unwrap(), "I'm nobody! Who are you?\nAre you nobody, too?\n");

    // 3) 출력 디렉토리가 없으면 에러(NotFound)
    let err = atomic_write(Path::new("q05_no_such_dir/out.txt"), b"x").unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::NotFound);

    // 4) out_path가 없으면 stdout으로 (화면에 한 줄 찍힌다)
    let config = Config::build(&args(&["minigrep", "dreary", "q05_poem.txt"])).unwrap();
    run(config).unwrap();

    fs::remove_file("q05_poem.txt").unwrap();
    fs::remove_file("q05_out.txt").unwrap();
    println!("ok");
}
