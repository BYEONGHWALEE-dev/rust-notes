# 14장 책 과제

원문에서 독자에게 직접 해 보라고 한 과제를 모았다. 모범 답안은 `../answers/exercises_NN.md`에 있다.

| 번호 | 폴더 | 과제 | 관련 절 |
|---|---|---|---|
| 01 | [01_add_two_crate](01_add_two_crate) | `add` 작업공간에 `add_two` 크레이트 추가하기 | 14.3 카고 작업공간 |
| 02 | [02_crate_doc_comments](02_crate_doc_comments) | `//!`·`///` 문서화 주석과 문서 테스트 직접 쓰기 | 14.2 Crates.io에 크레이트 배포하기 |

## 01. `add_two` 크레이트 추가하기

> 추가 연습을 위해 이 작업공간에 `add_one` 크레이트와 비슷한 방식으로 `add_two` 크레이트를 추가해 보세요!

- 출발점: `01_add_two_crate/add/` — 책의 `add` 작업공간(`adder` 바이너리 + `add_one` 라이브러리). 책 후반의 `rand` 의존성은 뺐다.
- 할 일:
  1. `add/` 안에서 `add_two` 라이브러리 크레이트를 만든다.
  2. 최상위 `Cargo.toml`의 `members`에 추가한다.
  3. `pub fn add_two(x: i32) -> i32`와 테스트를 쓴다.
  4. `adder`가 `add_two`에 경로 의존하도록 하고 `main`에서 호출한다.
- 실행: `cd 01_add_two_crate/add && cargo build && cargo run -p adder && cargo test -p add_two`

## 02. 문서화 주석 직접 쓰기

> 아이템 내 문서화 주석은 특히 크레이트와 모듈에 대해 기술할 때 유용합니다. 이를 이용해 주석이 담긴 것의 전체 목적을 설명해서 사용자들이 크레이트 구조를 이해할 수 있도록 해보세요.

- 출발점: `02_crate_doc_comments/src/lib.rs` — 문서가 하나도 없는 작은 라이브러리(`add_one`, `divide`, `shapes::Rectangle`).
- 할 일: 크레이트 `//!` 문서, `shapes` 모듈 `//!` 문서, 공개 아이템마다 `///` 문서(`# Examples`, 필요하면 `# Panics`)를 쓰고 문서 테스트를 통과시킨다.
- 실행: `cd 02_crate_doc_comments && cargo test && cargo doc --open`

## 참고 (코드 과제 아님)

14.2 `pub use` 절 끝의 "여러분이 설치한 크레이트 코드 몇 개를 열어서 내부 구조와 공개 API가 얼마나 다른지 살펴보세요."는 읽기 권유라서 폴더를 만들지 않았다.
