# 09장. 에러 처리

## 절 목차

- [에러 처리](https://doc.rust-kr.org/ch09-00-error-handling.html)
- [`panic!`으로 복구 불가능한 에러 처리하기](https://doc.rust-kr.org/ch09-01-unrecoverable-errors-with-panic.html)
- [`Result`로 복구 가능한 에러 처리하기](https://doc.rust-kr.org/ch09-02-recoverable-errors-with-result.html)
- [`panic!`이냐, `panic!`이 아니냐, 그것이 문제로다](https://doc.rust-kr.org/ch09-03-to-panic-or-not-to-panic.html)

## 공부 순서

1. PDF(또는 위 링크)로 절을 읽는다.
2. `examples/`의 예제를 보지 말고 먼저 직접 타이핑해 본다. 막히면 비교한다.
3. `exercises/`(책 과제)와 `problems/`(연습 문제)를 푼다.
4. `answers/`로 채점하고, 틀린 이유를 `notes/`에 남긴다.
5. 아래 3줄 요약을 채운다.

## 예제 목록

실행: `cd examples/<이름> && cargo run` (라이브러리 예제는 `cargo test`, 에러 예제는 `cargo build`로 에러 메시지 확인). 책에 나온 실제 출력은 각 폴더의 `output.txt`에 있다.

| 예제 | 절 | 설명 | 결과 |
|---|---|---|---|
| [listing-09-01](examples/listing-09-01) | `panic!`으로 복구 불가능한 에러 처리하기 | 예제 9-1: `panic!`을 일으키는 벡터의 끝을 넘어서는 요소에 대한 접근 시도 | 런타임 panic |
| [listing-09-03](examples/listing-09-03) | `Result`로 복구 가능한 에러 처리하기 | 예제 9-3: 파일 열기 | 출력 없음 |
| [listing-09-04](examples/listing-09-04) | `Result`로 복구 가능한 에러 처리하기 | 예제 9-4: `match` 표현식을 사용하여 반환 가능한 `Result` 배리언트들을 처리하기 | 런타임 panic |
| [listing-09-05](examples/listing-09-05) | `Result`로 복구 가능한 에러 처리하기 | 예제 9-5: 다른 종류의 에러를 다른 방식으로 처리하기 | 출력 없음 |
| [listing-09-06](examples/listing-09-06) | `Result`로 복구 가능한 에러 처리하기 | 예제 9-6: `match`를 이용하여 호출 코드 쪽으로 에러를 반환하는 함수 | 출력 없음 |
| [listing-09-07](examples/listing-09-07) | `Result`로 복구 가능한 에러 처리하기 | 예제 9-7: `?` 연산자를 이용하여 에러를 호출 코드 쪽으로 반환하는 함수 | 출력 없음 |
| [listing-09-08](examples/listing-09-08) | `Result`로 복구 가능한 에러 처리하기 | 예제 9-8: `?` 연산자 뒤에 메서드 호출을 연결하기 | 출력 없음 |
| [listing-09-09](examples/listing-09-09) | `Result`로 복구 가능한 에러 처리하기 | 예제 9-9: 파일을 열고, 읽는 대신 `fs::read_to_string`을 사용하기 | 출력 없음 |
| [listing-09-10](examples/listing-09-10) | `Result`로 복구 가능한 에러 처리하기 | 예제 9-10: `()`를 반환하는 `main`에서의 `?` 사용 시도는 컴파일되지 않습니다 | 의도된 컴파일 에러 |
| [listing-09-11](examples/listing-09-11) | `Result`로 복구 가능한 에러 처리하기 | 예제 9-11: `Option<T>` 값에 대한 `?` 연산자의 사용 | 출력 없음 |
| [listing-09-12](examples/listing-09-12) | `Result`로 복구 가능한 에러 처리하기 | 예제 9-12: `main`이 `Result<(), E>`를 반환하도록 하여 `Result` 값에 대한 `?` 사용 가능하게 하기 | 출력 없음 |
| [listing-09-13](examples/listing-09-13) | `panic!`이냐, `panic!`이 아니냐, 그것이 문제로다 | 예제 9-13: 1과 100 사이의 값일 때만 실행을 계속하는 `Guess` 타입 | 출력 없음 |
| [no-listing-01-panic](examples/no-listing-01-panic) | `panic!`으로 복구 불가능한 에러 처리하기 |  | 런타임 panic |
| [no-listing-04-unwrap](examples/no-listing-04-unwrap) | `Result`로 복구 가능한 에러 처리하기 |  | 출력 없음 |
| [no-listing-05-expect](examples/no-listing-05-expect) | `Result`로 복구 가능한 에러 처리하기 |  | 출력 없음 |
| [no-listing-08-unwrap-that-cant-fail](examples/no-listing-08-unwrap-that-cant-fail) | `panic!`이냐, `panic!`이 아니냐, 그것이 문제로다 |  | 출력 없음 |
| [no-listing-09-guess-out-of-range](examples/no-listing-09-guess-out-of-range) | `panic!`이냐, `panic!`이 아니냐, 그것이 문제로다 |  | 출력 없음 |

## OSTEP 연결

- OSTEP 5 Interlude: Process API — fork/exec/wait ↔ std::process::Command, -1/errno ↔ Result
- 자료: [ostep/](ostep/) (README, 예제, 문제·정답, Homework)
- 이 장 Rust 공부가 끝난 뒤 같은 세션 흐름(범위 → 설명 → 문제 3~4개 → 피드백 → 3줄 요약)으로 진행한다.

## 3줄 요약

1. 
2. 
3. 
