# 06장. 열거형과 패턴 매칭

## 절 목차

- [열거형과 패턴 매칭](https://doc.rust-kr.org/ch06-00-enums.html)
- [열거형 정의하기](https://doc.rust-kr.org/ch06-01-defining-an-enum.html)
- [`match` 제어 흐름 구조](https://doc.rust-kr.org/ch06-02-match.html)
- [`if let`을 사용한 간결한 제어 흐름](https://doc.rust-kr.org/ch06-03-if-let.html)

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
| [listing-06-01](examples/listing-06-01) | 열거형 정의하기 | 예제 6-1: `struct`를 사용해서 IP 주소의 데이터와 `IpAddrKind` 배리언트 저장하기 | 출력 없음 |
| [listing-06-02](examples/listing-06-02) | 열거형 정의하기 | 예제 6-2: `Message` 열거형은 각 배리언트가 다른 타입과 다른 양의 값을 저장합니다. | 출력 없음 |
| [listing-06-03](examples/listing-06-03) | `match` 제어 흐름 구조 | 예제 6-3: 열거형과 열거형의 배리언트를 패턴으로 사용하는 `match` 표현식 | 출력 없음 |
| [listing-06-04](examples/listing-06-04) | `match` 제어 흐름 구조 | 예제 6-4: `Quarter` 배리언트가 `UsState` 값도 담고 있는 `Coin` 열거형 | 출력 없음 |
| [listing-06-05](examples/listing-06-05) | `match` 제어 흐름 구조 | 예제 6-5: `Option<i32>` 상에서 `match`를 이용하는 함수 | 출력 없음 |
| [listing-06-06](examples/listing-06-06) | `if let`을 사용한 간결한 제어 흐름 | 예제 6-6: 어떤 값이 `Some` 일 때에만 코드를 실행하도록 하는 `match` | 출력 없음 |
| [no-listing-01-defining-enums](examples/no-listing-01-defining-enums) | 열거형 정의하기 |  | 출력 없음 |
| [no-listing-02-enum-with-data](examples/no-listing-02-enum-with-data) | 열거형 정의하기 |  | 출력 없음 |
| [no-listing-03-variants-with-different-data](examples/no-listing-03-variants-with-different-data) | 열거형 정의하기 |  | 출력 없음 |
| [no-listing-04-structs-similar-to-message-enum](examples/no-listing-04-structs-similar-to-message-enum) | 열거형 정의하기 |  | 출력 없음 |
| [no-listing-05-methods-on-enums](examples/no-listing-05-methods-on-enums) | 열거형 정의하기 |  | 출력 없음 |
| [no-listing-06-option-examples](examples/no-listing-06-option-examples) | 열거형 정의하기 |  | 출력 없음 |
| [no-listing-07-cant-use-option-directly](examples/no-listing-07-cant-use-option-directly) | 열거형 정의하기 |  | 의도된 컴파일 에러 |
| [no-listing-08-match-arm-multiple-lines](examples/no-listing-08-match-arm-multiple-lines) | `match` 제어 흐름 구조 |  | 출력 없음 |
| [no-listing-09-variable-in-pattern](examples/no-listing-09-variable-in-pattern) | `match` 제어 흐름 구조 |  | 출력 없음 |
| [no-listing-10-non-exhaustive-match](examples/no-listing-10-non-exhaustive-match) | `match` 제어 흐름 구조 |  | 의도된 컴파일 에러 |
| [no-listing-12-if-let](examples/no-listing-12-if-let) | `if let`을 사용한 간결한 제어 흐름 |  | 출력 없음 |
| [no-listing-13-count-and-announce-match](examples/no-listing-13-count-and-announce-match) | `if let`을 사용한 간결한 제어 흐름 |  | 출력 없음 |
| [no-listing-14-count-and-announce-if-let-else](examples/no-listing-14-count-and-announce-if-let-else) | `if let`을 사용한 간결한 제어 흐름 |  | 출력 없음 |
| [no-listing-15-binding-catchall](examples/no-listing-15-binding-catchall) | `match` 제어 흐름 구조 |  | 출력 없음 |
| [no-listing-16-underscore-catchall](examples/no-listing-16-underscore-catchall) | `match` 제어 흐름 구조 |  | 출력 없음 |
| [no-listing-17-underscore-unit](examples/no-listing-17-underscore-unit) | `match` 제어 흐름 구조 |  | 출력 없음 |

## OSTEP 연결

- OSTEP 4.4~4.5 Process States — 상태를 enum, 전이를 match로 (process-run.py Homework)
- 자료: [ostep/](ostep/) (README, 예제, 문제·정답, Homework)
- 이 장 Rust 공부가 끝난 뒤 같은 세션 흐름(범위 → 설명 → 문제 3~4개 → 피드백 → 3줄 요약)으로 진행한다.

## 3줄 요약

1. 
2. 
3. 
