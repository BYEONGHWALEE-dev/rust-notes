# 07장. 커져 가는 프로젝트를 패키지, 크레이트, 모듈로 관리하기

## 절 목차

- [커져 가는 프로젝트를 패키지, 크레이트, 모듈로 관리하기](https://doc.rust-kr.org/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [패키지와 크레이트](https://doc.rust-kr.org/ch07-01-packages-and-crates.html)
- [모듈을 정의하여 스코프 및 공개 여부 제어하기](https://doc.rust-kr.org/ch07-02-defining-modules-to-control-scope-and-privacy.html)
- [경로를 사용하여 모듈 트리의 아이템 참조하기](https://doc.rust-kr.org/ch07-03-paths-for-referring-to-an-item-in-the-module-tree.html)
- [`use` 키워드로 경로를 스코프 안으로 가져오기](https://doc.rust-kr.org/ch07-04-bringing-paths-into-scope-with-the-use-keyword.html)
- [별개의 파일로 모듈 분리하기](https://doc.rust-kr.org/ch07-05-separating-modules-into-different-files.html)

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
| [listing-07-01](examples/listing-07-01) | 모듈을 정의하여 스코프 및 공개 여부 제어하기 | 예제 7-1: 함수를 포함하는 별도의 모듈을 포함한 `front_of_house` 모듈 | 출력 없음 |
| [listing-07-03](examples/listing-07-03) | 경로를 사용하여 모듈 트리의 아이템 참조하기 | 예제 7-3: 절대 경로와 상대 경로로 `add_to_waitlist` 함수 호출하기 | 의도된 컴파일 에러 |
| [listing-07-05](examples/listing-07-05) | 경로를 사용하여 모듈 트리의 아이템 참조하기 | 예제 7-5: `eat_at_restaurant` 함수에서 `hosting` 모듈을 사용할 수 있도록 `pub`으로 선언 | 의도된 컴파일 에러 |
| [listing-07-07](examples/listing-07-07) | 경로를 사용하여 모듈 트리의 아이템 참조하기 | 예제 7-7: `mod hosting`, `fn add_to_waitlist` 에 `pub` 키워드를 추가해 `eat_at_restaurant` 함수에서 호출 가능하도록 만들기 | 출력 없음 |
| [listing-07-08](examples/listing-07-08) | 경로를 사용하여 모듈 트리의 아이템 참조하기 | 예제 7-8: `super`로 시작하는 상대 경로를 사용해 함수 호출하기 | 출력 없음 |
| [listing-07-09](examples/listing-07-09) | 경로를 사용하여 모듈 트리의 아이템 참조하기 | 예제 7-9: 일부 필드는 공개하고, 일부 필드는 비공개인 구조체 | 출력 없음 |
| [listing-07-10](examples/listing-07-10) | 경로를 사용하여 모듈 트리의 아이템 참조하기 | 예제 7-10: 열거형과 열거형의 모든 배리언트를 공개로 지정하기 | 출력 없음 |
| [listing-07-11](examples/listing-07-11) | `use` 키워드로 경로를 스코프 안으로 가져오기 | 예제 7-11: `use` 키워드로 모듈을 스코프 안으로 가져오기 | 출력 없음 |
| [listing-07-12](examples/listing-07-12) | `use` 키워드로 경로를 스코프 안으로 가져오기 | 예제 7-12: `use` 구문은 사용된 스코프 내에서만 적용됩니다 | 의도된 컴파일 에러 |
| [listing-07-13](examples/listing-07-13) | `use` 키워드로 경로를 스코프 안으로 가져오기 | 예제 7-13: `use` 키워드로 `add_to_waitlist` 함수를 직접 가져오기 (보편적이지 않은 작성 방식) | 출력 없음 |
| [listing-07-14](examples/listing-07-14) | `use` 키워드로 경로를 스코프 안으로 가져오기 | 예제 7-14: 보편적인 방식으로 `HashMap`을 스코프로 가져오기 | 출력 없음 |
| [listing-07-15](examples/listing-07-15) | `use` 키워드로 경로를 스코프 안으로 가져오기 | 예제 7-15: 이름이 같은 두 개의 타입을 동일한 스코프에 가져오려면 부모 모듈을 반드시 명시해야 합니다. | 출력 없음 |
| [listing-07-16](examples/listing-07-16) | `use` 키워드로 경로를 스코프 안으로 가져오기 | 예제 7-16: 스코프 안으로 가져온 타입의 이름을 `as` 키워드로 변경하기 | 출력 없음 |
| [listing-07-17](examples/listing-07-17) | `use` 키워드로 경로를 스코프 안으로 가져오기 | 예제 7-17: 다른 스코프의 코드에서 사용할 수 있도록 `pub use` 사용 | 출력 없음 |
| [listing-07-18](examples/listing-07-18) | `use` 키워드로 경로를 스코프 안으로 가져오기 | 예제 7-18: 중첩 경로를 사용해, 경로의 앞부분이 같은 여러 아이템을 스코프로 가져오기 | 출력 없음 |
| [listing-07-19](examples/listing-07-19) | `use` 키워드로 경로를 스코프 안으로 가져오기 | 예제 7-19: 하위 경로가 같은 두 `use` 구문 | 출력 없음 |
| [listing-07-20](examples/listing-07-20) | `use` 키워드로 경로를 스코프 안으로 가져오기 | 예제 7-20: 예제 7-19의 두 경로를 `use` 구문 하나로 합치기 | 출력 없음 |
| [listing-07-21-and-22](examples/listing-07-21-and-22) | 별개의 파일로 모듈 분리하기 | 예제 7-21: 본문이 *src/front_of_house.rs*에 위치할 `front_of_house` 모듈 선언하기 | 출력 없음 |
| [no-listing-01-use-std-unnested](examples/no-listing-01-use-std-unnested) | `use` 키워드로 경로를 스코프 안으로 가져오기 |  | 출력 없음 |
| [no-listing-02-extracting-hosting](examples/no-listing-02-extracting-hosting) | 별개의 파일로 모듈 분리하기 |  | 출력 없음 |
| [quick-reference-example](examples/quick-reference-example) | 모듈을 정의하여 스코프 및 공개 여부 제어하기 |  | 정상 |

## OSTEP 연결

- OSTEP 6 Limited Direct Execution — 모듈 공개 범위로 보는 user/kernel 경계, syscall·context switch 비용 측정
- 자료: [ostep/](ostep/) (README, 예제, 문제·정답, Homework)
- 이 장 Rust 공부가 끝난 뒤 같은 세션 흐름(범위 → 설명 → 문제 3~4개 → 피드백 → 3줄 요약)으로 진행한다.

## 3줄 요약

1. 
2. 
3. 
