# 11장. 자동화 테스트 작성하기

## 절 목차

- [자동화 테스트 작성하기](https://doc.rust-kr.org/ch11-00-testing.html)
- [테스트 작성 방법](https://doc.rust-kr.org/ch11-01-writing-tests.html)
- [테스트 실행 방법 제어하기](https://doc.rust-kr.org/ch11-02-running-tests.html)
- [테스트 조직화](https://doc.rust-kr.org/ch11-03-test-organization.html)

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
| [listing-11-01](examples/listing-11-01) | 테스트 작성 방법 | 예제 11-1: `cargo new` 명령어로 자동 생성된 테스트 모듈과 함수 | 정상 |
| [listing-11-03](examples/listing-11-03) | 테스트 작성 방법 | 예제 11-3: `panic!` 매크로를 호출하여 실패하도록 만든 테스트 추가 | 런타임 panic |
| [listing-11-05](examples/listing-11-05) | 테스트 작성 방법 | 예제 11-5: 5장 `Rectangle` 구조체와 `can_hold` 메서드 | 출력 없음 |
| [listing-11-06](examples/listing-11-06) | 테스트 작성 방법 | 예제 11-6: 큰 사각형이 작은 사각형을 정말로 포함할 수 있는지 검사하는 `can_hold` 메서드 테스트 | 정상 |
| [listing-11-07](examples/listing-11-07) | 테스트 작성 방법 | 예제 11-7: `assert_eq!` 매크로를 이용한 `add_two` 함수 테스트 | 정상 |
| [listing-11-08](examples/listing-11-08) | 테스트 작성 방법 | 예제 11-8: `panic!` 발생 테스트 | 정상 |
| [listing-11-09](examples/listing-11-09) | 테스트 작성 방법 | 예제 11-9: 특정한 부분 문자열을 포함하는 패닉 메시지를 사용한 `panic!`에 대한 테스트 | 출력 없음 |
| [listing-11-10](examples/listing-11-10) | 테스트 실행 방법 제어하기 | 예제 11-10: `println!`을 호출하는 함수 테스트 | 런타임 panic |
| [listing-11-11](examples/listing-11-11) | 테스트 실행 방법 제어하기 | 예제 11-11: 세 가지 서로 다른 이름의 테스트 | 정상 |
| [listing-11-12](examples/listing-11-12) | 테스트 조직화 | 예제 11-12: 비공개 함수 테스트하기 | 출력 없음 |
| [listing-11-13](examples/listing-11-13) | 테스트 조직화 | 예제 11-13: `adder` 크레이트 내 함수를 테스트하는 통합 테스트 | 정상 |
| [no-listing-01-changing-test-name](examples/no-listing-01-changing-test-name) | 테스트 작성 방법 |  | 정상 |
| [no-listing-02-adding-another-rectangle-test](examples/no-listing-02-adding-another-rectangle-test) | 테스트 작성 방법 |  | 정상 |
| [no-listing-03-introducing-a-bug](examples/no-listing-03-introducing-a-bug) | 테스트 작성 방법 |  | 런타임 panic |
| [no-listing-04-bug-in-add-two](examples/no-listing-04-bug-in-add-two) | 테스트 작성 방법 |  | 런타임 panic |
| [no-listing-05-greeter](examples/no-listing-05-greeter) | 테스트 작성 방법 |  | 출력 없음 |
| [no-listing-06-greeter-with-bug](examples/no-listing-06-greeter-with-bug) | 테스트 작성 방법 |  | 런타임 panic |
| [no-listing-07-custom-failure-message](examples/no-listing-07-custom-failure-message) | 테스트 작성 방법 |  | 런타임 panic |
| [no-listing-08-guess-with-bug](examples/no-listing-08-guess-with-bug) | 테스트 작성 방법 |  | 테스트 실패(의도) |
| [no-listing-09-guess-with-panic-msg-bug](examples/no-listing-09-guess-with-panic-msg-bug) | 테스트 작성 방법 |  | 런타임 panic |
| [no-listing-10-result-in-tests](examples/no-listing-10-result-in-tests) | 테스트 작성 방법 |  | 출력 없음 |
| [no-listing-11-ignore-a-test](examples/no-listing-11-ignore-a-test) | 테스트 실행 방법 제어하기 |  | 정상 |
| [no-listing-12-shared-test-code-problem](examples/no-listing-12-shared-test-code-problem) | 테스트 조직화 |  | 정상 |
| [no-listing-13-fix-shared-test-code-problem](examples/no-listing-13-fix-shared-test-code-problem) | 테스트 조직화 |  | 출력 없음 |
| [output-only-01-show-output](examples/output-only-01-show-output) | 테스트 실행 방법 제어하기 |  | 런타임 panic |
| [output-only-02-single-test](examples/output-only-02-single-test) | 테스트 실행 방법 제어하기 |  | 정상 |
| [output-only-03-multiple-tests](examples/output-only-03-multiple-tests) | 테스트 실행 방법 제어하기 |  | 정상 |
| [output-only-04-running-ignored](examples/output-only-04-running-ignored) | 테스트 실행 방법 제어하기 |  | 정상 |
| [output-only-05-single-integration](examples/output-only-05-single-integration) | 테스트 조직화 |  | 정상 |

## 3줄 요약

1. 
2. 
3. 
