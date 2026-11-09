// 과제 01 — 대소문자 구분 옵션을 커맨드 라인 인수와 환경 변수 둘 다로 제어하기 (12.5 환경 변수 사용하기)
// 출발점: 예제 12-24 (examples/listing-12-24/src/main.rs). 크레이트 이름만 바꿨다.
//
// TODO: 사용법 메시지(인수 파싱 실패 시)에 새 옵션을 알려 주도록 바꿀지 결정한다.

use std::env;
use std::process;

use ex01_ignore_case_arg_or_env::Config;

fn main() {
    let args: Vec<String> = env::args().collect();

    let config = Config::build(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    if let Err(e) = ex01_ignore_case_arg_or_env::run(config) {
        eprintln!("Application error: {e}");
        process::exit(1);
    }
}
