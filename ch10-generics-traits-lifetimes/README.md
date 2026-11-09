# 10장. 제네릭 타입, 트레이트, 라이프타임

## 절 목차

- [제네릭 타입, 트레이트, 라이프타임](https://doc.rust-kr.org/ch10-00-generics.html)
- [제네릭 데이터 타입](https://doc.rust-kr.org/ch10-01-syntax.html)
- [트레이트로 공통된 동작을 정의하기](https://doc.rust-kr.org/ch10-02-traits.html)
- [라이프타임으로 참조자의 유효성 검증하기](https://doc.rust-kr.org/ch10-03-lifetime-syntax.html)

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
| [listing-10-01](examples/listing-10-01) | 제네릭 타입, 트레이트, 라이프타임 | 예제 10-1: 숫자 리스트에서 가장 큰 수 찾기 | 출력 없음 |
| [listing-10-02](examples/listing-10-02) | 제네릭 타입, 트레이트, 라이프타임 | 예제 10-2: *두* 개의 숫자 리스트에서 가장 큰 숫자를 찾는 코드 | 출력 없음 |
| [listing-10-03](examples/listing-10-03) | 제네릭 타입, 트레이트, 라이프타임 | 예제 10-3: 두 리스트에서 가장 큰 수를 찾는 추상화된 코드 | 출력 없음 |
| [listing-10-04](examples/listing-10-04) | 제네릭 데이터 타입 | 예제 10-4: 이름과 타입 시그니처만 다른 두 함수 | 출력 없음 |
| [listing-10-05](examples/listing-10-05) | 제네릭 데이터 타입 | 예제 10-5: 제네릭 타입 매개변수를 이용한 `largest` 함수; 아직 컴파일되지는 않습니다 | 의도된 컴파일 에러 |
| [listing-10-06](examples/listing-10-06) | 제네릭 데이터 타입 | 예제 10-6: `T` 타입의 값 `x`, `y`를 갖는 `Point<T>` 구조체 | 출력 없음 |
| [listing-10-07](examples/listing-10-07) | 제네릭 데이터 타입 | 예제 10-7: `x`와 `y` 필드는 둘 다 동일한 제네릭 데이터 타입 `T`이므로 같은 타입이어야 합니다 | 의도된 컴파일 에러 |
| [listing-10-08](examples/listing-10-08) | 제네릭 데이터 타입 | 예제 10-8: 두 타입의 제네릭을 사용하여, `x`와 `y`가 서로 다른 타입의 값이 될 수 있는 `Point<T, U>` | 출력 없음 |
| [listing-10-09](examples/listing-10-09) | 제네릭 데이터 타입 | 예제 10-9: `T` 타입의 `x` 필드에 대한 참조자를 반환하는 `x` 메서드를 `Point<T>`에 정의 | 출력 없음 |
| [listing-10-10](examples/listing-10-10) | 제네릭 데이터 타입 | 예제 10-10: 구조체의 제네릭 타입 매개변수 `T`가 특정 구체적 타입인 경우에만 적용되는 `impl` 블록 | 출력 없음 |
| [listing-10-11](examples/listing-10-11) | 제네릭 데이터 타입 | 예제 10-11: 구조체 정의와 다른 제네릭 타입을 사용하는 메서드 | 출력 없음 |
| [listing-10-12](examples/listing-10-12) | 트레이트로 공통된 동작을 정의하기 | 예제 10-12: `summarize` 메서드가 제공하는 동작으로 구성된 `Summary` 트레이트 | 출력 없음 |
| [listing-10-13](examples/listing-10-13) | 트레이트로 공통된 동작을 정의하기 | 예제 10-13: `NewsArticle`과 `Tweet` 타입에 `Summary` 트레이트 구현하기 | 출력 없음 |
| [listing-10-14](examples/listing-10-14) | 트레이트로 공통된 동작을 정의하기 | 예제 10-14: `summarize` 메서드의 기본 구현이 있는 `Summary` 트레이트 정의하기 | 출력 없음 |
| [listing-10-15](examples/listing-10-15) | 트레이트로 공통된 동작을 정의하기 | 예제 10-15: 트레이트 바운드를 이용해 제네릭 타입에 조건부로 메서드 구현하기 | 출력 없음 |
| [listing-10-16](examples/listing-10-16) | 라이프타임으로 참조자의 유효성 검증하기 | 예제 10-16: 스코프 밖으로 벗어난 값을 참조하는 코드 | 의도된 컴파일 에러 |
| [listing-10-17](examples/listing-10-17) | 라이프타임으로 참조자의 유효성 검증하기 | 예제 10-17: `r`, `x`의 라이프타임을 각각 `'a`, `'b`로 표현한 주석 | 출력 없음 |
| [listing-10-18](examples/listing-10-18) | 라이프타임으로 참조자의 유효성 검증하기 | 예제 10-18: 데이터의 라이프타임이 참조자의 라이프타임보다 길어서 문제없는 코드 | 출력 없음 |
| [listing-10-19](examples/listing-10-19) | 라이프타임으로 참조자의 유효성 검증하기 | 예제 10-19: 두 문자열 슬라이스 중 긴 쪽을 찾기 위해 `longest` 함수를 호출하는 `main` 함수 | 출력 없음 |
| [listing-10-20](examples/listing-10-20) | 라이프타임으로 참조자의 유효성 검증하기 | 예제 10-20: 두 문자열 슬라이스 중 긴 쪽을 반환하는 `longest` 함수 (컴파일되지 않음) | 의도된 컴파일 에러 |
| [listing-10-21](examples/listing-10-21) | 라이프타임으로 참조자의 유효성 검증하기 | 예제 10-21: 시그니처 내 모든 참조자가 동일한 라이프타임 `'a`를 가져야 함을 나타낸 `longest` 함수 정의 | 출력 없음 |
| [listing-10-22](examples/listing-10-22) | 라이프타임으로 참조자의 유효성 검증하기 | 예제 10-22: 서로 다른 구체적인 라이프타임을 가진 `String` 값의 참조자로 `longest` 함수 호출하기 | 출력 없음 |
| [listing-10-23](examples/listing-10-23) | 라이프타임으로 참조자의 유효성 검증하기 | 예제 10-24: `string2`가 스코프 밖으로 벗어나고 나서 `result` 사용해 보기 | 의도된 컴파일 에러 |
| [listing-10-24](examples/listing-10-24) | 라이프타임으로 참조자의 유효성 검증하기 | 예제 10-24: 참조자를 보유하여 라이프타임 명시가 필요한 구조체 | 출력 없음 |
| [listing-10-25](examples/listing-10-25) | 라이프타임으로 참조자의 유효성 검증하기 | 예제 10-25: 4장에서 정의했던, 매개변수, 반환 타입이 참조자인데도 라이프타임 명시 없이 컴파일 가능한 함수 | 출력 없음 |
| [no-listing-01-calling-trait-method](examples/no-listing-01-calling-trait-method) | 트레이트로 공통된 동작을 정의하기 |  | 출력 없음 |
| [no-listing-02-calling-default-impl](examples/no-listing-02-calling-default-impl) | 트레이트로 공통된 동작을 정의하기 |  | 출력 없음 |
| [no-listing-03-default-impl-calls-other-methods](examples/no-listing-03-default-impl-calls-other-methods) | 트레이트로 공통된 동작을 정의하기 |  | 출력 없음 |
| [no-listing-04-traits-as-parameters](examples/no-listing-04-traits-as-parameters) | 트레이트로 공통된 동작을 정의하기 |  | 출력 없음 |
| [no-listing-05-returning-impl-trait](examples/no-listing-05-returning-impl-trait) | 트레이트로 공통된 동작을 정의하기 |  | 출력 없음 |
| [no-listing-06-impl-trait-returns-one-type](examples/no-listing-06-impl-trait-returns-one-type) | 트레이트로 공통된 동작을 정의하기 |  | 출력 없음 |
| [no-listing-07-where-clause](examples/no-listing-07-where-clause) | 트레이트로 공통된 동작을 정의하기 |  | 출력 없음 |
| [no-listing-08-only-one-reference-with-lifetime](examples/no-listing-08-only-one-reference-with-lifetime) | 라이프타임으로 참조자의 유효성 검증하기 |  | 출력 없음 |
| [no-listing-09-unrelated-lifetime](examples/no-listing-09-unrelated-lifetime) | 라이프타임으로 참조자의 유효성 검증하기 |  | 의도된 컴파일 에러 |
| [no-listing-10-lifetimes-on-methods](examples/no-listing-10-lifetimes-on-methods) | 라이프타임으로 참조자의 유효성 검증하기 |  | 출력 없음 |
| [no-listing-11-generics-traits-and-lifetimes](examples/no-listing-11-generics-traits-and-lifetimes) | 라이프타임으로 참조자의 유효성 검증하기 |  | 출력 없음 |

## OSTEP 연결

- OSTEP 7 이어서 + 8 MLFQ(선택) — trait Scheduler와 제네릭 시뮬레이터
- 자료: [ostep/](ostep/) (README, 예제, 문제·정답, Homework)
- 이 장 Rust 공부가 끝난 뒤 같은 세션 흐름(범위 → 설명 → 문제 3~4개 → 피드백 → 3줄 요약)으로 진행한다.

## 3줄 요약

1. 
2. 
3. 
