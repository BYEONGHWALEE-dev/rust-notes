# 12장. I/O 프로젝트: 커맨드 라인 프로그램 만들기

## 절 목차

- [I/O 프로젝트: 커맨드 라인 프로그램 만들기](https://doc.rust-kr.org/ch12-00-an-io-project.html)
- [커맨드 라인 인수 받기](https://doc.rust-kr.org/ch12-01-accepting-command-line-arguments.html)
- [파일 읽기](https://doc.rust-kr.org/ch12-02-reading-a-file.html)
- [모듈성과 에러 처리 향상을 위한 리팩터링](https://doc.rust-kr.org/ch12-03-improving-error-handling-and-modularity.html)
- [테스트 주도 개발로 라이브러리 기능 개발하기](https://doc.rust-kr.org/ch12-04-testing-the-librarys-functionality.html)
- [환경 변수 사용하기](https://doc.rust-kr.org/ch12-05-working-with-environment-variables.html)
- [표준 출력 대신 표준 에러로 에러 메시지 작성하기](https://doc.rust-kr.org/ch12-06-writing-to-stderr-instead-of-stdout.html)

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
| [listing-12-01](examples/listing-12-01) | 커맨드 라인 인수 받기 | 예제 12-1: 커맨드 라인 인수들을 벡터로 모으고 출력하기 | 정상 |
| [listing-12-02](examples/listing-12-02) | 커맨드 라인 인수 받기 | 예제 12-2: 질의 (query) 인수와 파일 경로 인수를 담은 변수 생성하기 | 정상 |
| [listing-12-03](examples/listing-12-03) | 파일 읽기 | 예제 12-3: 에밀리 딕킨슨의 시는 좋은 테스트 케이스를 만들어 줍니다 | 출력 없음 |
| [listing-12-04](examples/listing-12-04) | 파일 읽기 | 예제 12-4: 두 번째 인수로 명시된 파일의 내용물 읽기 | 정상 |
| [listing-12-05](examples/listing-12-05) | 모듈성과 에러 처리 향상을 위한 리팩터링 | 예제 12-5: `main`으로부터 `parse_config` 함수 추출 | 출력 없음 |
| [listing-12-06](examples/listing-12-06) | 모듈성과 에러 처리 향상을 위한 리팩터링 | 예제 12-6: `Config` 구조체의 인스턴스를 반환하도록 하는 `parse_config` 리팩터링 | 출력 없음 |
| [listing-12-07](examples/listing-12-07) | 모듈성과 에러 처리 향상을 위한 리팩터링 | 예제 12-7: `parse_config`를 `Config::new`로 변경하기 | 런타임 panic |
| [listing-12-08](examples/listing-12-08) | 모듈성과 에러 처리 향상을 위한 리팩터링 | 예제 12-8: 인수의 개수 검사 추가 | 런타임 panic |
| [listing-12-09](examples/listing-12-09) | 모듈성과 에러 처리 향상을 위한 리팩터링 | 예제 12-9: `Config::build`로부터 `Result` 반환하기 | 출력 없음 |
| [listing-12-10](examples/listing-12-10) | 모듈성과 에러 처리 향상을 위한 리팩터링 | 예제 12-10: `Config` 생성이 실패했을 경우 에러 코드와 함께 종료하기 | 정상 |
| [listing-12-11](examples/listing-12-11) | 모듈성과 에러 처리 향상을 위한 리팩터링 | 예제 12-11: 나머지 프로그램 로직을 담는 `run` 함수 추출 | 출력 없음 |
| [listing-12-12](examples/listing-12-12) | 모듈성과 에러 처리 향상을 위한 리팩터링 | 예제 12-12: `run` 함수가 `Result`를 반환하도록 변경하기 | 정상 |
| [listing-12-13](examples/listing-12-13) | 모듈성과 에러 처리 향상을 위한 리팩터링 | 예제 12-13: `Config`와 `run`을 *src/lib.rs* 안으로 옮기기 | 출력 없음 |
| [listing-12-14](examples/listing-12-14) | 모듈성과 에러 처리 향상을 위한 리팩터링 | 예제 12-14: *src/main.rs*에서 `minigrep` 라이브러리 크레이트 사용하기 | 출력 없음 |
| [listing-12-15](examples/listing-12-15) | 테스트 주도 개발로 라이브러리 기능 개발하기 | 예제 12-15: 구현하고자 하는 `search` 함수를 위한 실패하는 테스트 만들기 | 출력 없음 |
| [listing-12-16](examples/listing-12-16) | 테스트 주도 개발로 라이브러리 기능 개발하기 | 예제 12-16: 테스트가 딱 컴파일만 될 정도의 `search` 함수 정의하기 | 런타임 panic |
| [listing-12-17](examples/listing-12-17) | 테스트 주도 개발로 라이브러리 기능 개발하기 | 예제 12-17: `contents`의 각 줄에 대한 반복 | 출력 없음 |
| [listing-12-18](examples/listing-12-18) | 테스트 주도 개발로 라이브러리 기능 개발하기 | 예제 12-18: 라인이 `query`의 문자열을 포함하는지 알아보기 위한 기능 추가하기 | 출력 없음 |
| [listing-12-19](examples/listing-12-19) | 테스트 주도 개발로 라이브러리 기능 개발하기 | 예제 12-19: 매칭된 라인들을 저장하여 반환될 수 있게 하기 | 정상 |
| [listing-12-20](examples/listing-12-20) | 환경 변수 사용하기 | 예제 12-20: 추가하려는 대소문자 구분 없는 함수를 위한 새로운 실패 테스트 추가하기 | 출력 없음 |
| [listing-12-21](examples/listing-12-21) | 환경 변수 사용하기 | 예제 12-21: 질의어와 라인을 비교하기 전에 소문자로 만드는 `search_case_insensitive` 함수 정의하기 | 정상 |
| [listing-12-22](examples/listing-12-22) | 환경 변수 사용하기 |  | 출력 없음 |
| [listing-12-23](examples/listing-12-23) | 환경 변수 사용하기 | 예제 12-23: `IGNORE_CASE`라는 이름의 환경 변수의 값을 검사하기 | 정상 |
| [listing-12-24](examples/listing-12-24) | 표준 출력 대신 표준 에러로 에러 메시지 작성하기 | 예제 12-24: `eprintln!`를 사용하여 표준 출력 대신 표준 에러로 에러 메시지 작성하기 | 출력 없음 |
| [no-listing-01-handling-errors-in-main](examples/no-listing-01-handling-errors-in-main) | 모듈성과 에러 처리 향상을 위한 리팩터링 |  | 출력 없음 |
| [no-listing-02-using-search-in-run](examples/no-listing-02-using-search-in-run) | 테스트 주도 개발로 라이브러리 기능 개발하기 |  | 정상 |
| [output-only-01-with-args](examples/output-only-01-with-args) | 커맨드 라인 인수 받기 |  | 정상 |
| [output-only-02-missing-lifetimes](examples/output-only-02-missing-lifetimes) | 테스트 주도 개발로 라이브러리 기능 개발하기 |  | 의도된 컴파일 에러 |
| [output-only-03-multiple-matches](examples/output-only-03-multiple-matches) | 테스트 주도 개발로 라이브러리 기능 개발하기 |  | 정상 |
| [output-only-04-no-matches](examples/output-only-04-no-matches) | 테스트 주도 개발로 라이브러리 기능 개발하기 |  | 정상 |

## OSTEP 연결

- OSTEP 39 Interlude: Files and Directories — std::fs ↔ open/read/write/fsync/rename
- 자료: [ostep/](ostep/) (README, 예제, 문제·정답, Homework)
- 이 장 Rust 공부가 끝난 뒤 같은 세션 흐름(범위 → 설명 → 문제 3~4개 → 피드백 → 3줄 요약)으로 진행한다.

## 3줄 요약

1. 
2. 
3. 
