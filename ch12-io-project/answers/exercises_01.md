# 과제 01 모범 답안 — 대소문자 구분 옵션을 인수와 환경 변수로 제어하기

> 검증: 미실행 (Rust 미설치 상태에서 작성. `cd exercises/01_ignore_case_arg_or_env && cargo test`로 확인할 것)

## 설계 결정

1. **커맨드 라인 인수가 환경 변수를 이긴다.** 환경 변수는 셸 세션 전체에 걸린 "기본값"이고, 인수는 이번 실행에서 사용자가 명시한 "의도"다. 대부분의 CLI 도구(예: `git`의 설정 vs 옵션)가 같은 우선순위를 쓴다.
2. 옵션은 위치 인수 두 개(`query`, `file_path`) **뒤에** 온다. 12장 수준의 단순한 파싱(`args[1]`, `args[2]`)을 유지하기 위해서다.
3. 옵션 두 개를 둔다: `--ignore-case`(또는 `-i`)는 무시, `--case-sensitive`(또는 `-s`)는 구분. 둘 다 주면 **마지막 것**이 이긴다.
4. 알 수 없는 옵션은 에러로 돌려준다. 오타(`--ignore_case`)를 조용히 무시하면 사용자가 원하지 않는 결과를 받기 때문이다.
5. 우선순위 결정은 환경 변수를 직접 읽지 않는 순수 함수 `resolve_ignore_case`로 뗀다. 테스트에서 `env::set_var`로 환경 변수를 바꾸면 병렬로 도는 다른 테스트와 간섭할 수 있기 때문이다(11.2 "테스트를 병렬 혹은 순차적으로 실행하기").

## 바뀐 부분 (`src/lib.rs`)

```rust
impl Config {
    pub fn build(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("not enough arguments");
        }

        let query = args[1].clone();
        let file_path = args[2].clone();

        let flag = parse_case_flag(&args[3..])?;
        let ignore_case = resolve_ignore_case(flag, env::var("IGNORE_CASE").is_ok());

        Ok(Config {
            query,
            file_path,
            ignore_case,
        })
    }
}

/// 옵션 목록에서 대소문자 옵션을 찾는다.
/// Some(true) = 무시, Some(false) = 구분, None = 옵션 없음.
fn parse_case_flag(options: &[String]) -> Result<Option<bool>, &'static str> {
    let mut flag = None;

    for opt in options {
        match opt.as_str() {
            "--ignore-case" | "-i" => flag = Some(true),
            "--case-sensitive" | "-s" => flag = Some(false),
            _ => return Err("unknown option (use --ignore-case or --case-sensitive)"),
        }
    }

    Ok(flag)
}

/// 인수가 있으면 인수를 따르고, 없을 때만 환경 변수를 따른다.
fn resolve_ignore_case(flag: Option<bool>, env_ignore_case: bool) -> bool {
    match flag {
        Some(ignore_case) => ignore_case,
        None => env_ignore_case,
    }
}
```

`tests` 모듈에 추가:

```rust
    #[test]
    fn flag_wins_over_env() {
        assert!(!resolve_ignore_case(Some(false), true));
        assert!(resolve_ignore_case(Some(true), false));
    }

    #[test]
    fn env_used_when_no_flag() {
        assert!(resolve_ignore_case(None, true));
        assert!(!resolve_ignore_case(None, false));
    }

    #[test]
    fn last_flag_wins() {
        let opts = vec![String::from("-i"), String::from("--case-sensitive")];
        assert_eq!(Ok(Some(false)), parse_case_flag(&opts));
    }

    #[test]
    fn unknown_option_is_error() {
        let opts = vec![String::from("--ignore_case")];
        assert!(parse_case_flag(&opts).is_err());
    }
```

`main.rs`는 바꿀 필요가 없다. 사용법을 알려 주고 싶다면 `Problem parsing arguments: {err}` 다음 줄에 `eprintln!("Usage: minigrep <query> <file> [--ignore-case|--case-sensitive]");`를 추가한다. 표준 에러로 내보내는 이유는 12.6과 같다.

## 확인 명령

```sh
cd exercises/01_ignore_case_arg_or_env
cargo run -- to poem.txt                                   # 구분: Are you nobody, too? / How dreary to be somebody!
IGNORE_CASE=1 cargo run -- to poem.txt                     # 무시: To tell your name the livelong day 등 4줄
cargo run -- to poem.txt --ignore-case                     # 무시 (인수)
IGNORE_CASE=1 cargo run -- to poem.txt --case-sensitive    # 구분 (인수가 이김)
cargo run -- to poem.txt --ignore_case                     # Problem parsing arguments: unknown option ...
cargo test
```

## 생각해 볼 점

- 반대 우선순위(환경 변수가 이김)를 고르는 경우: 관리자가 환경 변수로 정책을 강제해야 하는 상황. 일반 사용자 도구에서는 드물다.
- `env::var("IGNORE_CASE").is_ok()`는 값과 상관없이 "설정만 돼 있으면" 참이다. 그래서 `IGNORE_CASE=0`도 무시 모드가 된다. `Ok(v)`일 때 `v != "0" && v != "false"`처럼 값을 해석하도록 바꾸는 것도 개선점이다.
- 옵션을 위치 인수 앞에도 허용하려면 `args`를 한 번 훑으며 `-`로 시작하는 것과 아닌 것을 나눠야 한다. 13장에서 반복자로 `Config::build`를 다시 쓸 때 시도해 볼 만하다.
