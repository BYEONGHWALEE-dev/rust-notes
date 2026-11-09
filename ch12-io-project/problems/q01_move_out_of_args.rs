// 문제 q01 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 12.3 모듈성과 에러 처리 향상을 위한 리팩터링
// 실행: rustc --edition 2021 q01_move_out_of_args.rs && ./q01_move_out_of_args
// 질문: 이 코드는 컴파일되지 않는다. 에러가 나는 줄과 이유를 적고,
//       서로 다른 방법 두 가지 이상으로 고친 뒤 각 방법의 트레이드오프를 비교해 보라.
//       (고친 뒤 출력은 `query = needle, file_path = haystack.txt` 이어야 한다.)

struct Config {
    query: String,
    file_path: String,
}

impl Config {
    fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let query = args[1];
        let file_path = args[2];

        Ok(Config { query, file_path })
    }
}

fn main() {
    let args = vec![
        String::from("minigrep"),
        String::from("needle"),
        String::from("haystack.txt"),
    ];

    let config = Config::build(&args).unwrap();
    println!("query = {}, file_path = {}", config.query, config.file_path);
}
