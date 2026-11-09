# 19장. 고급 기능

## 절 목차

- [고급 기능](https://doc.rust-kr.org/ch19-00-advanced-features.html)
- [안전하지 않은 러스트](https://doc.rust-kr.org/ch19-01-unsafe-rust.html)
- [고급 트레이트](https://doc.rust-kr.org/ch19-03-advanced-traits.html)
- [고급 타입](https://doc.rust-kr.org/ch19-04-advanced-types.html)
- [고급 함수와 클로저](https://doc.rust-kr.org/ch19-05-advanced-functions-and-closures.html)
- [매크로](https://doc.rust-kr.org/ch19-06-macros.html)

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
| [listing-19-01](examples/listing-19-01) | 안전하지 않은 러스트 | 예제 19-1: 참조자로부터 원시 포인터 생성하기 | 출력 없음 |
| [listing-19-02](examples/listing-19-02) | 안전하지 않은 러스트 | 예제 19-2: 임의 메모리 주소를 가리키는 원시 포인터 생성하기 | 출력 없음 |
| [listing-19-03](examples/listing-19-03) | 안전하지 않은 러스트 | 예제 19-3: `unsafe` 블록 내에서 원시 포인터 역참조하기 | 출력 없음 |
| [listing-19-04](examples/listing-19-04) | 안전하지 않은 러스트 | 예제 19-4: 안전한 `split_at_mut` 함수 사용하기 | 출력 없음 |
| [listing-19-05](examples/listing-19-05) | 안전하지 않은 러스트 | 예제 19-5: 안전한 러스트만 사용하여 `split_at_mut` 구현 시도하기 | 의도된 컴파일 에러 |
| [listing-19-06](examples/listing-19-06) | 안전하지 않은 러스트 | 예제 19-6: `split_at_mut` 함수의 구현체에서 안전하지 않은 코드 사용하기 | 출력 없음 |
| [listing-19-07](examples/listing-19-07) | 안전하지 않은 러스트 | 예제 19-7: 임의의 메모리 위치로부터 슬라이스 생성하기 | 출력 없음 |
| [listing-19-08](examples/listing-19-08) | 안전하지 않은 러스트 | 예제 19-8: 다른 언어에 정의된 `extern` 함수의 선언 및 호출 | 출력 없음 |
| [listing-19-09](examples/listing-19-09) | 안전하지 않은 러스트 | 예제 19-9: 불변 정적 변수의 정의 및 사용 | 출력 없음 |
| [listing-19-10](examples/listing-19-10) | 안전하지 않은 러스트 | 예제 19-10: 가변 정적 변수를 읽거나 쓰는 것은 안전하지 않습니다 | 출력 없음 |
| [listing-19-11](examples/listing-19-11) | 안전하지 않은 러스트 | 예제 19-11: 안전하지 않은 트레이트의 정의 및 구현 | 출력 없음 |
| [listing-19-12](examples/listing-19-12) | 고급 트레이트 | 예제 19-12: 연관 타입 `Item`이 있는 `Iterator` 트레이트의 정의 | 출력 없음 |
| [listing-19-13](examples/listing-19-13) | 고급 트레이트 | 예제 19-13: 제네릭을 사용한 `Iterator` 트레이트의 가상 정의 | 출력 없음 |
| [listing-19-14](examples/listing-19-14) | 고급 트레이트 | 예제 19-14: `Add` 트레이트를 구현하여 `Point` 인스턴스에 대한 `+` 연산자 오버로딩하기 | 출력 없음 |
| [listing-19-15](examples/listing-19-15) | 고급 트레이트 | 예제 19-15: `Millimeters`와 `Meters`를 더하기 위하여 `Millimeters`에 대한 `Add` 트레이트 구현하기 | 출력 없음 |
| [listing-19-16](examples/listing-19-16) | 고급 트레이트 | 예제 19-16: 두 트레이트에는 `fly` 메서드가 있도록 정의되어 `Human` 타입에 대해 구현되었고, `Human`에 직접 `fly` 메서드가 구현되어 있습니다 | 출력 없음 |
| [listing-19-17](examples/listing-19-17) | 고급 트레이트 | 예제 19-17: `Human` 인스턴스에 `fly` 호출하기 | 출력 없음 |
| [listing-19-18](examples/listing-19-18) | 고급 트레이트 | 예제 19-18: 호출하고자 하는 트레이트의 `fly` 메서드 지정하기 | 정상 |
| [listing-19-19](examples/listing-19-19) | 고급 트레이트 | 예제 19-19: 연관 함수가 있는 트레이트와 이 트레이트를 구현하면서 동시에 같은 이름의 연관 함수가 있는 타입 | 정상 |
| [listing-19-20](examples/listing-19-20) | 고급 트레이트 | 예제 19-20: `Animal` 트레이트의 `baby_name`을 호출하는 시도이지만, 러스트는 어떤 구현체를 사용해야 하는지 알지 못합니다 | 의도된 컴파일 에러 |
| [listing-19-21](examples/listing-19-21) | 고급 트레이트 | 예제 19-21: 완전 정규화 문법을 사용하여 `Dog`에 구현된 `Animal` 트레이트의 `baby_name`을 호출하고자 함을 지정하기 | 정상 |
| [listing-19-22](examples/listing-19-22) | 고급 트레이트 | 예제 19-22: `Display`의 기능을 요구하는 `OutlinePrint` 트레이트 구현하기 | 출력 없음 |
| [listing-19-23](examples/listing-19-23) | 고급 트레이트 | 예제 19-23: `Display` 구현을 위해서 `Vec<String>`을 감싼 `Wrapper` 타입 만들기 | 출력 없음 |
| [listing-19-24](examples/listing-19-24) | 고급 타입 | 예제 19-24: 수많은 곳에 긴 타입 사용하기 | 출력 없음 |
| [listing-19-25](examples/listing-19-25) | 고급 타입 | 예제 19-25: 타입 별칭 `Thunk`을 도입하여 반복 줄이기 | 출력 없음 |
| [listing-19-27](examples/listing-19-27) | 고급 함수와 클로저 | 예제 19-27: `fn` 타입을 사용하여 함수 포인터를 인수로 허용하기 | 출력 없음 |
| [listing-19-28](examples/listing-19-28) | 매크로 | 예제 19-28: 간소화된 버전의 `vec!` 매크로 정의 | 출력 없음 |
| [listing-19-30](examples/listing-19-30) | 매크로 | 예제 19-30: 우리의 절차적 매크로를 사용할 때 크레이트 사용자가 작성할 수 있게 될 코드 | 출력 없음 |
| [listing-19-31](examples/listing-19-31) | 매크로 |  | 출력 없음 |
| [listing-19-33](examples/listing-19-33) | 매크로 | 예제 19-33: 파싱된 러스트 코드를 사용하여 `HelloMacro` 트레이트 구현하기 | 출력 없음 |
| [no-listing-01-unsafe-fn](examples/no-listing-01-unsafe-fn) | 안전하지 않은 러스트 |  | 출력 없음 |
| [no-listing-02-impl-outlineprint-for-point](examples/no-listing-02-impl-outlineprint-for-point) | 고급 트레이트 |  | 의도된 컴파일 에러 |
| [no-listing-03-impl-display-for-point](examples/no-listing-03-impl-display-for-point) | 고급 트레이트 |  | 출력 없음 |
| [no-listing-04-kilometers-alias](examples/no-listing-04-kilometers-alias) | 고급 타입 |  | 출력 없음 |
| [no-listing-05-write-trait](examples/no-listing-05-write-trait) | 고급 타입 |  | 출력 없음 |
| [no-listing-06-result-alias](examples/no-listing-06-result-alias) | 고급 타입 |  | 출력 없음 |
| [no-listing-07-never-type](examples/no-listing-07-never-type) | 고급 타입 |  | 출력 없음 |
| [no-listing-08-match-arms-different-types](examples/no-listing-08-match-arms-different-types) | 고급 타입 |  | 출력 없음 |
| [no-listing-09-unwrap-definition](examples/no-listing-09-unwrap-definition) | 고급 타입 |  | 출력 없음 |
| [no-listing-10-loop-returns-never](examples/no-listing-10-loop-returns-never) | 고급 타입 |  | 출력 없음 |
| [no-listing-11-cant-create-str](examples/no-listing-11-cant-create-str) | 고급 타입 |  | 출력 없음 |
| [no-listing-12-generic-fn-definition](examples/no-listing-12-generic-fn-definition) | 고급 타입 |  | 출력 없음 |
| [no-listing-13-generic-implicit-sized-bound](examples/no-listing-13-generic-implicit-sized-bound) | 고급 타입 |  | 출력 없음 |
| [no-listing-14-generic-maybe-sized](examples/no-listing-14-generic-maybe-sized) | 고급 타입 |  | 출력 없음 |
| [no-listing-15-map-closure](examples/no-listing-15-map-closure) | 고급 함수와 클로저 |  | 출력 없음 |
| [no-listing-16-map-function](examples/no-listing-16-map-function) | 고급 함수와 클로저 |  | 출력 없음 |
| [no-listing-17-map-initializer](examples/no-listing-17-map-initializer) | 고급 함수와 클로저 |  | 출력 없음 |
| [no-listing-18-returns-closure](examples/no-listing-18-returns-closure) | 고급 함수와 클로저 |  | 의도된 컴파일 에러 |
| [no-listing-19-returns-closure-trait-object](examples/no-listing-19-returns-closure-trait-object) | 고급 함수와 클로저 |  | 출력 없음 |
| [no-listing-20-impl-hellomacro-for-pancakes](examples/no-listing-20-impl-hellomacro-for-pancakes) | 매크로 |  | 출력 없음 |
| [no-listing-21-pancakes](examples/no-listing-21-pancakes) | 매크로 |  | 출력 없음 |
| [no-listing-22-iterator-on-counter](examples/no-listing-22-iterator-on-counter) | 고급 트레이트 |  | 출력 없음 |
| [output-only-01-missing-unsafe](examples/output-only-01-missing-unsafe) | 안전하지 않은 러스트 |  | 의도된 컴파일 에러 |

## OSTEP 연결

- OSTEP 15 Address Translation, 18 Paging, 19 TLB, 20 Smaller Tables — PTE 비트 연산, 페이지 테이블 워크, raw pointer bump allocator
- 자료: [ostep/](ostep/) (README, 예제, 문제·정답, Homework)
- 이 장 Rust 공부가 끝난 뒤 같은 세션 흐름(범위 → 설명 → 문제 3~4개 → 피드백 → 3줄 요약)으로 진행한다.

## 3줄 요약

1. 
2. 
3. 
