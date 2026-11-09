# 18장. 패턴과 매칭

## 절 목차

- [패턴과 매칭](https://doc.rust-kr.org/ch18-00-patterns.html)
- [패턴이 사용될 수 있는 모든 곳](https://doc.rust-kr.org/ch18-01-all-the-places-for-patterns.html)
- [반박 가능성: 패턴이 매칭에 실패할지의 여부](https://doc.rust-kr.org/ch18-02-refutability.html)
- [패턴 문법](https://doc.rust-kr.org/ch18-03-pattern-syntax.html)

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
| [listing-18-01](examples/listing-18-01) | 패턴이 사용될 수 있는 모든 곳 | 예제 18-1: `if let`, `else if`, `else if let`, `else`의 혼합 | 출력 없음 |
| [listing-18-02](examples/listing-18-02) | 패턴이 사용될 수 있는 모든 곳 | 예제 18-2: `while let`을 사용하여 `stack.pop()`이 `Some`을 반환하는 한 값을 출력하기 | 출력 없음 |
| [listing-18-03](examples/listing-18-03) | 패턴이 사용될 수 있는 모든 곳 | 예제 18-3: `for` 루프에서 패턴을 사용하여 튜플 분해하기 | 정상 |
| [listing-18-04](examples/listing-18-04) | 패턴이 사용될 수 있는 모든 곳 | 예제 18-4: 패턴을 사용해 튜플을 분해하여 세 변수를 한 번에 만들기 | 출력 없음 |
| [listing-18-05](examples/listing-18-05) | 패턴이 사용될 수 있는 모든 곳 | 예제 18-5: 변수 개수가 튜플의 요소 개수와 맞지 않는 부정확한 패턴 구성 | 의도된 컴파일 에러 |
| [listing-18-06](examples/listing-18-06) | 패턴이 사용될 수 있는 모든 곳 | 예제 18-6: 매개변수에서 패턴을 사용하는 함수 시그니처 | 출력 없음 |
| [listing-18-07](examples/listing-18-07) | 패턴이 사용될 수 있는 모든 곳 | 예제 18-7: 튜플을 분해하는 매개변수를 가진 함수 | 출력 없음 |
| [listing-18-08](examples/listing-18-08) | 반박 가능성: 패턴이 매칭에 실패할지의 여부 | 예제 18-8: `let`에서 반박 가능한 패턴의 사용 시도하기 | 의도된 컴파일 에러 |
| [listing-18-09](examples/listing-18-09) | 반박 가능성: 패턴이 매칭에 실패할지의 여부 | 예제 18-9: `let` 대신 반박 가능한 패턴과 함께 `if let`과 코드 블록 사용하기 | 출력 없음 |
| [listing-18-10](examples/listing-18-10) | 반박 가능성: 패턴이 매칭에 실패할지의 여부 | 예제 18-10: `if let`에 반박 불가능한 패턴 사용 시도하기 | 정상 |
| [listing-18-11](examples/listing-18-11) | 패턴 문법 | 예제 18-11: 섀도잉된 변수 `y`가 도입된 갈래를 갖는 `match` 표현식 | 출력 없음 |
| [listing-18-12](examples/listing-18-12) | 패턴 문법 | 예제 18-12: 구조체 필드를 별도의 변수로 분해하기 | 출력 없음 |
| [listing-18-13](examples/listing-18-13) | 패턴 문법 | 예제 18-13: 구조체 필드 축약법을 사용한 구조체 필드 해체하기 | 출력 없음 |
| [listing-18-14](examples/listing-18-14) | 패턴 문법 | 예제 18-14: 패턴 하나로 리터럴 값과 매칭 하면서 해체하기 | 출력 없음 |
| [listing-18-15](examples/listing-18-15) | 패턴 문법 | 예제 18-15: 다른 종류의 값을 가진 열거형 배리언트 해체하기 | 출력 없음 |
| [listing-18-16](examples/listing-18-16) | 패턴 문법 | 예제 18-16: 중첩된 열거형에 대한 매칭 | 출력 없음 |
| [listing-18-17](examples/listing-18-17) | 패턴 문법 | 예제 18-17: 함수 시그니처에 `_` 하기 | 출력 없음 |
| [listing-18-18](examples/listing-18-18) | 패턴 문법 | 예제 18-18: `Some` 배리언트에 매칭되는 패턴에서 `Some` 내부 값을 사용할 필요가 없을 경우 패턴 내에 밑줄 사용하기 | 출력 없음 |
| [listing-18-19](examples/listing-18-19) | 패턴 문법 | 예제 18-19: 튜플의 여러 부분 무시하기 | 출력 없음 |
| [listing-18-20](examples/listing-18-20) | 패턴 문법 | 예제 18-20: 밑줄로 시작하는 변수명으로 사용하지 않는 변수에 대한 경고 피하기 | 출력 없음 |
| [listing-18-21](examples/listing-18-21) | 패턴 문법 | 예제 18-21: 밑줄로 시작하는 사용하지 않는 변수는 여전히 값을 바인딩하여 값의 소유권을 가져갈 수 있습니다 | 출력 없음 |
| [listing-18-22](examples/listing-18-22) | 패턴 문법 | 예제 18-22: 밑줄을 사용하는 것은 값을 바인딩하지 않습니다 | 출력 없음 |
| [listing-18-23](examples/listing-18-23) | 패턴 문법 | 예제 18-23: `..`를 사용하여 `x`를 제외한 `Point`의 모든 필드 무시하기 | 출력 없음 |
| [listing-18-24](examples/listing-18-24) | 패턴 문법 | 예제 18-24: 튜플에서 첫 번째와 마지막 값만 매칭하고 나머지 모든 값 무시하기 | 출력 없음 |
| [listing-18-25](examples/listing-18-25) | 패턴 문법 | 예제 18-25: `..`을 모호한 방법으로 사용 시도하기 | 의도된 컴파일 에러 |
| [listing-18-26](examples/listing-18-26) | 패턴 문법 | 예제 18-26: 패턴에 매치 가드 추가하기 | 출력 없음 |
| [listing-18-27](examples/listing-18-27) | 패턴 문법 | 예제 18-27: 매치 가드를 사용하여 외부 변수 값과 같은지 테스트하기 | 출력 없음 |
| [listing-18-28](examples/listing-18-28) | 패턴 문법 | 예제 18-28: 다중 패턴에 매치 가드 조합하기 | 출력 없음 |
| [listing-18-29](examples/listing-18-29) | 패턴 문법 | 예제 18-29: `@`를 사용하여 값을 테스트하는 동시에 값 바인딩도 하기 | 출력 없음 |
| [no-listing-01-literals](examples/no-listing-01-literals) | 패턴 문법 |  | 출력 없음 |
| [no-listing-02-multiple-patterns](examples/no-listing-02-multiple-patterns) | 패턴 문법 |  | 출력 없음 |
| [no-listing-03-ranges](examples/no-listing-03-ranges) | 패턴 문법 |  | 출력 없음 |
| [no-listing-04-ranges-of-char](examples/no-listing-04-ranges-of-char) | 패턴 문법 |  | 출력 없음 |
| [no-listing-05-destructuring-structs-and-tuples](examples/no-listing-05-destructuring-structs-and-tuples) | 패턴 문법 |  | 출력 없음 |

## OSTEP 연결

- OSTEP 16 Segmentation — 주소 상위 비트를 match로 세그먼트 선택
- 자료: [ostep/](ostep/) (README, 예제, 문제·정답, Homework)
- 이 장 Rust 공부가 끝난 뒤 같은 세션 흐름(범위 → 설명 → 문제 3~4개 → 피드백 → 3줄 요약)으로 진행한다.

## 3줄 요약

1. 
2. 
3. 
