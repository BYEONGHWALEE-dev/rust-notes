// 문제 q03 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 12.3 모듈성과 에러 처리 향상을 위한 리팩터링 / 12.6 표준 출력 대신 표준 에러로 에러 메시지 작성하기
// 실행: rustc --edition 2021 q03_exit_and_stderr.rs
//       ./q03_exit_and_stderr > out.txt; echo "exit=$?"
//       cat out.txt
// 질문:
//   (1) 두 번째 명령을 실행했을 때 터미널에 보이는 줄을 모두 적어라.
//   (2) out.txt의 내용은?
//   (3) 컴파일할 때 경고가 나오는가? 나온다면 무엇에 대한 경고인가?

use std::process;

struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        Ok(Config { query, file_path })
    }
}

fn main() {
    let args = vec![String::from("minigrep"), String::from("needle")];
    println!("start: {} args", args.len());

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    println!("Searching for {}", config.query);
}
