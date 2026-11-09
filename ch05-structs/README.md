# 05장. 구조체로 연관된 데이터를 구조화하기

## 절 목차

- [구조체로 연관된 데이터를 구조화하기](https://doc.rust-kr.org/ch05-00-structs.html)
- [구조체 정의 및 인스턴트화](https://doc.rust-kr.org/ch05-01-defining-structs.html)
- [구조체를 사용한 예제 프로그램](https://doc.rust-kr.org/ch05-02-example-structs.html)
- [메서드 문법](https://doc.rust-kr.org/ch05-03-method-syntax.html)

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
| [listing-05-01](examples/listing-05-01) | 구조체 정의 및 인스턴트화 | 예제 5-1: 사용자 계정 정보를 저장하는 `User` 구조체 정의 | 출력 없음 |
| [listing-05-02](examples/listing-05-02) | 구조체 정의 및 인스턴트화 | 예제 5-2: `User` 구조체의 인스턴스 생성 | 출력 없음 |
| [listing-05-03](examples/listing-05-03) | 구조체 정의 및 인스턴트화 | 예제 5-3: `User` 인스턴스의 `email` 필드 값 변경 | 출력 없음 |
| [listing-05-04](examples/listing-05-04) | 구조체 정의 및 인스턴트화 | 예제 5-4: 사용자의 이메일과 이름을 전달받고 `User` 인스턴스를 반환하는 `build_user` 함수 | 출력 없음 |
| [listing-05-05](examples/listing-05-05) | 구조체 정의 및 인스턴트화 | 예제 5-5: 변수명과 필드명이 같던 `username`, `email`에 필드 초기화 축약법을 적용한 `build_user` 함수 | 출력 없음 |
| [listing-05-06](examples/listing-05-06) | 구조체 정의 및 인스턴트화 | 예제 5-6: `user1`의 값 중 하나를 다르게 한 새로운 `User` 인스턴스 생성하기 | 출력 없음 |
| [listing-05-07](examples/listing-05-07) | 구조체 정의 및 인스턴트화 | 예제 5-7: 새로운 `email` 값으로 `User` 구조체의 인스턴스를 생성하되, 나머지 필드는 구조체 업데이트 문법으로 `user1`의 필드 값을 사용하기 | 출력 없음 |
| [listing-05-08](examples/listing-05-08) | 구조체를 사용한 예제 프로그램 | 예제 5-8: 각 변수에 지정된 너비와 높이로 사각형 넓이 계산하기 | 정상 |
| [listing-05-09](examples/listing-05-09) | 구조체를 사용한 예제 프로그램 | 예제 5-9: 사각형의 너비와 높이를 튜플로 명시하는 코드 | 출력 없음 |
| [listing-05-10](examples/listing-05-10) | 구조체를 사용한 예제 프로그램 | 예제 5-10: `Rectangle` 구조체 정의 | 출력 없음 |
| [listing-05-11](examples/listing-05-11) | 구조체를 사용한 예제 프로그램 | 예제 5-11: `Rectangle` 인스턴스 출력을 시도해 본 모습 | 의도된 컴파일 에러 |
| [listing-05-12](examples/listing-05-12) | 구조체를 사용한 예제 프로그램 | 예제 5-12: `Rectangle` 인스턴스를 디버그 출력 형식으로 사용하기 위해, 속성을 추가하여 `Debug` 트레이트 파생 (derive) 하기 | 정상 |
| [listing-05-13](examples/listing-05-13) | 메서드 문법 | 예제 5-13: `Rectangle` 구조체에 `area` 메서드 정의하기 | 출력 없음 |
| [listing-05-14](examples/listing-05-14) | 메서드 문법 | 예제 5-14: `can_hold` 메서드를 작성하고 나면 작동할 코드 | 출력 없음 |
| [listing-05-15](examples/listing-05-15) | 메서드 문법 | 예제 5-15: 다른 `Rectangle` 인스턴스를 매개변수로 갖는 `can_hold` 메서드를 `Rectangle`에 구현 | 출력 없음 |
| [listing-05-16](examples/listing-05-16) | 메서드 문법 | 예제 5-16: 예제 5-15를 여러 `impl` 블록을 사용하도록 재작성하기 | 출력 없음 |
| [no-listing-01-tuple-structs](examples/no-listing-01-tuple-structs) | 구조체 정의 및 인스턴트화 |  | 출력 없음 |
| [no-listing-02-reference-in-struct](examples/no-listing-02-reference-in-struct) | (본문 미참조) |  | 의도된 컴파일 에러 |
| [no-listing-03-associated-functions](examples/no-listing-03-associated-functions) | 메서드 문법 |  | 출력 없음 |
| [no-listing-04-unit-like-structs](examples/no-listing-04-unit-like-structs) | 구조체 정의 및 인스턴트화 |  | 출력 없음 |
| [no-listing-05-dbg-macro](examples/no-listing-05-dbg-macro) | 구조체를 사용한 예제 프로그램 |  | 정상 |
| [no-listing-06-method-field-interaction](examples/no-listing-06-method-field-interaction) | 메서드 문법 |  | 출력 없음 |
| [output-only-01-debug](examples/output-only-01-debug) | 구조체를 사용한 예제 프로그램 |  | 의도된 컴파일 에러 |
| [output-only-02-pretty-debug](examples/output-only-02-pretty-debug) | 구조체를 사용한 예제 프로그램 |  | 정상 |

## OSTEP 연결

- OSTEP 4.1~4.3 The Abstraction: The Process — PCB를 struct로
- 자료: [ostep/](ostep/) (README, 예제, 문제·정답, Homework)
- 이 장 Rust 공부가 끝난 뒤 같은 세션 흐름(범위 → 설명 → 문제 3~4개 → 피드백 → 3줄 요약)으로 진행한다.

## 3줄 요약

1. 
2. 
3. 
