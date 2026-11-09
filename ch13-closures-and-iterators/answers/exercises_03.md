# 과제 03 모범 답안 — `search_case_insensitive`를 반복자로

> 검증: 미실행 (Rust 미설치 상태에서 작성. `cd exercises/03_search_case_insensitive_iter && cargo test`로 확인할 것)

## 바꾼 코드

```rust
pub fn search_case_insensitive<'a>(
    query: &str,
    contents: &'a str,
) -> Vec<&'a str> {
    let query = query.to_lowercase();

    contents
        .lines()
        .filter(|line| line.to_lowercase().contains(&query))
        .collect()
}
```

## 예상 결과

- `cargo test`: `case_sensitive`, `case_insensitive` 두 테스트 모두 통과 (`test result: ok. 2 passed`).
- `IGNORE_CASE=1 cargo run -- to poem.txt`: 원래와 같은 네 줄(`Are you nobody, too?`, `How dreary to be somebody!`, `To tell your name the livelong day`, `To an admiring bog!`).

## 해설

- `let query = query.to_lowercase();`는 클로저 밖에 둔다. 클로저 안에 두면 줄마다 소문자 `String`을 새로 만든다.
- 클로저는 `query`(`String`)를 불변 참조로 캡처한다. `contains`에는 원래 루프 버전처럼 `&query`를 넘긴다.
- `filter`의 클로저 인자 `line`은 `&&str`이다. `line.to_lowercase()`는 자동 역참조로 `str::to_lowercase`를 부른다.
- 반환 타입이 `Vec<&'a str>`로 정해져 있어서 `collect`의 대상 타입을 따로 적지 않아도 된다.
- 결과 벡터에 들어가는 것은 소문자로 바꾼 임시 `String`이 아니라 원래 `contents`의 슬라이스(`line`)다. 그래서 라이프타임 `'a`가 유지된다.
