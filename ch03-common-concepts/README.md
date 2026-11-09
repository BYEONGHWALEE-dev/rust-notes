# 03장. 일반적인 프로그래밍 개념

## 절 목차

- [일반적인 프로그래밍 개념](https://doc.rust-kr.org/ch03-00-common-programming-concepts.html)
- [변수와 가변성](https://doc.rust-kr.org/ch03-01-variables-and-mutability.html)
- [데이터 타입](https://doc.rust-kr.org/ch03-02-data-types.html)
- [함수](https://doc.rust-kr.org/ch03-03-how-functions-work.html)
- [주석](https://doc.rust-kr.org/ch03-04-comments.html)
- [제어 흐름문](https://doc.rust-kr.org/ch03-05-control-flow.html)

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
| [listing-03-01](examples/listing-03-01) | 함수 | 예제 3-1: 구문 하나로 되어있는 `main` 함수 | 출력 없음 |
| [listing-03-02](examples/listing-03-02) | 제어 흐름문 | 예제 3-2: `if` 표현식의 결과를 변수에 할당하기 | 정상 |
| [listing-03-03](examples/listing-03-03) | 제어 흐름문 | 예제 3-3: `while` 반복문을 사용하여 조건이 참인 동안 코드를 반복 실행하기 | 출력 없음 |
| [listing-03-04](examples/listing-03-04) | 제어 흐름문 | 예제 3-4: `while` 반복문을 사용하여 컬렉션의 각 요소 순회하기 | 정상 |
| [listing-03-05](examples/listing-03-05) | 제어 흐름문 | 예제 3-5: `for` 반복문을 이용하여 콜랙션의 각 요소 순회하기 | 출력 없음 |
| [no-listing-01-variables-are-immutable](examples/no-listing-01-variables-are-immutable) | 변수와 가변성 |  | 의도된 컴파일 에러 |
| [no-listing-02-adding-mut](examples/no-listing-02-adding-mut) | 변수와 가변성 |  | 정상 |
| [no-listing-03-shadowing](examples/no-listing-03-shadowing) | 변수와 가변성 |  | 정상 |
| [no-listing-04-shadowing-can-change-types](examples/no-listing-04-shadowing-can-change-types) | 변수와 가변성 |  | 출력 없음 |
| [no-listing-05-mut-cant-change-types](examples/no-listing-05-mut-cant-change-types) | 변수와 가변성 |  | 의도된 컴파일 에러 |
| [no-listing-06-floating-point](examples/no-listing-06-floating-point) | 데이터 타입 |  | 출력 없음 |
| [no-listing-07-numeric-operations](examples/no-listing-07-numeric-operations) | 데이터 타입 |  | 출력 없음 |
| [no-listing-08-boolean](examples/no-listing-08-boolean) | 데이터 타입 |  | 출력 없음 |
| [no-listing-09-char](examples/no-listing-09-char) | 데이터 타입 |  | 출력 없음 |
| [no-listing-10-tuples](examples/no-listing-10-tuples) | 데이터 타입 |  | 출력 없음 |
| [no-listing-11-destructuring-tuples](examples/no-listing-11-destructuring-tuples) | 데이터 타입 |  | 출력 없음 |
| [no-listing-12-tuple-indexing](examples/no-listing-12-tuple-indexing) | 데이터 타입 |  | 출력 없음 |
| [no-listing-13-arrays](examples/no-listing-13-arrays) | 데이터 타입 |  | 출력 없음 |
| [no-listing-14-array-indexing](examples/no-listing-14-array-indexing) | 데이터 타입 |  | 출력 없음 |
| [no-listing-15-invalid-array-access](examples/no-listing-15-invalid-array-access) | 데이터 타입 |  | 출력 없음 |
| [no-listing-16-functions](examples/no-listing-16-functions) | 함수 |  | 정상 |
| [no-listing-17-functions-with-parameters](examples/no-listing-17-functions-with-parameters) | 함수 |  | 정상 |
| [no-listing-18-functions-with-multiple-parameters](examples/no-listing-18-functions-with-multiple-parameters) | 함수 |  | 정상 |
| [no-listing-19-statements-vs-expressions](examples/no-listing-19-statements-vs-expressions) | 함수 |  | 의도된 컴파일 에러 |
| [no-listing-20-blocks-are-expressions](examples/no-listing-20-blocks-are-expressions) | 함수 |  | 출력 없음 |
| [no-listing-21-function-return-values](examples/no-listing-21-function-return-values) | 함수 |  | 정상 |
| [no-listing-22-function-parameter-and-return](examples/no-listing-22-function-parameter-and-return) | 함수 |  | 출력 없음 |
| [no-listing-23-statements-dont-return-values](examples/no-listing-23-statements-dont-return-values) | 함수 |  | 의도된 컴파일 에러 |
| [no-listing-24-comments-end-of-line](examples/no-listing-24-comments-end-of-line) | 주석 |  | 출력 없음 |
| [no-listing-25-comments-above-line](examples/no-listing-25-comments-above-line) | 주석 |  | 출력 없음 |
| [no-listing-26-if-true](examples/no-listing-26-if-true) | 제어 흐름문 |  | 정상 |
| [no-listing-27-if-false](examples/no-listing-27-if-false) | 제어 흐름문 |  | 정상 |
| [no-listing-28-if-condition-must-be-bool](examples/no-listing-28-if-condition-must-be-bool) | 제어 흐름문 |  | 의도된 컴파일 에러 |
| [no-listing-29-if-not-equal-0](examples/no-listing-29-if-not-equal-0) | 제어 흐름문 |  | 출력 없음 |
| [no-listing-30-else-if](examples/no-listing-30-else-if) | 제어 흐름문 |  | 정상 |
| [no-listing-31-arms-must-return-same-type](examples/no-listing-31-arms-must-return-same-type) | 제어 흐름문 |  | 의도된 컴파일 에러 |
| [no-listing-32-5-loop-labels](examples/no-listing-32-5-loop-labels) | 제어 흐름문 |  | 정상 |
| [no-listing-32-loop](examples/no-listing-32-loop) | 제어 흐름문 |  | 출력 없음 |
| [no-listing-33-return-value-from-loop](examples/no-listing-33-return-value-from-loop) | 제어 흐름문 |  | 출력 없음 |
| [no-listing-34-for-range](examples/no-listing-34-for-range) | 제어 흐름문 |  | 출력 없음 |
| [output-only-01-no-type-annotations](examples/output-only-01-no-type-annotations) | 데이터 타입 | 표 3-1: 러스트의 정수형 타입들 | 의도된 컴파일 에러 |

## 3줄 요약

1. 
2. 
3. 
