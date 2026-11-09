# 14장. 카고와 Crates.io 더 알아보기

## 절 목차

- [카고와 Crates.io 더 알아보기](https://doc.rust-kr.org/ch14-00-more-about-cargo.html)
- [릴리즈 프로필을 통한 빌드 커스터마이징하기](https://doc.rust-kr.org/ch14-01-release-profiles.html)
- [Crates.io에 크레이트 배포하기](https://doc.rust-kr.org/ch14-02-publishing-to-crates-io.html)
- [카고 작업공간](https://doc.rust-kr.org/ch14-03-cargo-workspaces.html)
- [`cargo install`로 Crates.io에 있는 바이너리 설치하기](https://doc.rust-kr.org/ch14-04-installing-binaries.html)
- [커스텀 명령어로 카고 확장하기](https://doc.rust-kr.org/ch14-05-extending-cargo.html)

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
| [listing-14-01](examples/listing-14-01) | Crates.io에 크레이트 배포하기 | 예제 14-1: 함수에 대한 문서화 주석 | 출력 없음 |
| [listing-14-02](examples/listing-14-02) | Crates.io에 크레이트 배포하기 | 예제 14-2: `my_crate` 크레이트 전체에 대한 문서 | 출력 없음 |
| [listing-14-03](examples/listing-14-03) | Crates.io에 크레이트 배포하기 | 예제 14-3: `kinds`와 `utils` 모듈에 아이템을 구성한 `art` 라이브러리 | 출력 없음 |
| [listing-14-04](examples/listing-14-04) | Crates.io에 크레이트 배포하기 | 예제 14-4: `art` 크레이트의 내부 구조에서 내보내진 아이템을 이용하는 크레이트 | 출력 없음 |
| [listing-14-05](examples/listing-14-05) | Crates.io에 크레이트 배포하기 | 예제 14-5: `pub use` 구문을 추가하여 아이템을 다시 내보내기 | 출력 없음 |
| [listing-14-06](examples/listing-14-06) | Crates.io에 크레이트 배포하기 | 예제 14-6: `art` 크레이트의 다시 내보내진 아이템을 사용하는 프로그램 | 출력 없음 |
| [listing-14-07](examples/listing-14-07) | 카고 작업공간 | 예제 14-7: `adder` 크레이트에서 `add_one` 라이브러리 크레이트 사용하기 | 출력 없음 |
| [no-listing-01-workspace-with-adder-crate](examples/no-listing-01-workspace-with-adder-crate) | 카고 작업공간 |  | 출력 없음 |
| [no-listing-02-workspace-with-two-crates](examples/no-listing-02-workspace-with-two-crates) | 카고 작업공간 |  | 출력 없음 |
| [no-listing-03-workspace-with-external-dependency](examples/no-listing-03-workspace-with-external-dependency) | 카고 작업공간 |  | 출력 없음 |
| [no-listing-04-workspace-with-tests](examples/no-listing-04-workspace-with-tests) | 카고 작업공간 |  | 출력 없음 |
| [output-only-01-adder-crate](examples/output-only-01-adder-crate) | (본문 미참조) |  | 출력 없음 |
| [output-only-02-add-one](examples/output-only-02-add-one) | (본문 미참조) |  | 출력 없음 |
| [output-only-03-use-rand](examples/output-only-03-use-rand) | (본문 미참조) |  | 출력 없음 |

## 3줄 요약

1. 
2. 
3. 
