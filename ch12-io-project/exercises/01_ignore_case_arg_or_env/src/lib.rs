// 과제 01 — 대소문자 구분 옵션을 커맨드 라인 인수와 환경 변수 둘 다로 제어하기 (12.5 환경 변수 사용하기)
// 출발점: 예제 12-24 (examples/listing-12-24/src/lib.rs). 지금은 IGNORE_CASE 환경 변수만 본다.
//
// 할 일:
// 1. 커맨드 라인 인수로도 대소문자 구분 여부를 정할 수 있게 한다.
//    예: `cargo run -- to poem.txt --ignore-case` / `cargo run -- to poem.txt --case-sensitive`
//    (옵션 이름과 위치는 자유롭게 정해도 된다.)
// 2. 인수와 환경 변수가 서로 반대로 설정된 경우 어느 쪽이 이기는지 정하고, 그 규칙을 코드와 주석에 남긴다.
//    예: `IGNORE_CASE=1 cargo run -- to poem.txt --case-sensitive` 는 어떻게 동작해야 하나?
// 3. 알 수 없는 옵션이 들어오면 어떻게 할지 정한다(무시? 에러?).
// 4. 우선순위 결정 로직을 테스트할 수 있게 만든다. 환경 변수를 테스트 안에서 바꾸면
//    병렬로 도는 다른 테스트에 영향을 주므로(11.2), 환경 변수 값을 인수로 받는 순수 함수로
//    떼어 내는 방법을 고려해 본다.
// 5. 아래 tests 모듈에 우선순위 규칙을 검증하는 테스트를 추가한다.

use std::env;
use std::error::Error;
use std::fs;

pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        // TODO: args[3..]의 옵션과 환경 변수를 함께 보고 ignore_case를 정한다.
        let ignore_case = env::var("IGNORE_CASE").is_ok();

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}

pub fn run(config: Config) -> Result<(), Box<dyn Error>> {
    let contents = fs::read_to_string(config.file_path)?;

    let results = if config.ignore_case {
        search_case_insensitive(&config.query, &contents)
    } else {
        search(&config.query, &contents)
    };

    for line in results {
        println!("{line}");
    }

    Ok(())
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

pub fn search_case_insensitive<'a>(
    query: &str,
    contents: &'a str,
) -> Vec<&'a str> {
    let query = query.to_lowercase();
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.to_lowercase().contains(&query) {
            results.push(line);
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {
        let query = "duct";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Duct tape.";

        assert_eq!(vec!["safe, fast, productive."], search(query, contents));
    }

    #[test]
    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe, fast, productive.
Pick three.
Trust me.";

        assert_eq!(
            vec!["Rust:", "Trust me."],
            search_case_insensitive(query, contents)
        );
    }

    // TODO: 우선순위 규칙 테스트를 추가한다.
}
