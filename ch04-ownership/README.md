# 04장. 소유권 이해하기

## 절 목차

- [소유권 이해하기](https://doc.rust-kr.org/ch04-00-understanding-ownership.html)
- [소유권이 뭔가요?](https://doc.rust-kr.org/ch04-01-what-is-ownership.html)
- [참조와 대여](https://doc.rust-kr.org/ch04-02-references-and-borrowing.html)
- [슬라이스](https://doc.rust-kr.org/ch04-03-slices.html)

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
| [listing-04-01](examples/listing-04-01) | 소유권이 뭔가요? | 예제 4-1: 변수와, 해당 변수가 유효한 스코프 | 출력 없음 |
| [listing-04-02](examples/listing-04-02) | 소유권이 뭔가요? | 예제 4-2: 변수 `x`의 정숫값을 `y`에 대입하기 | 출력 없음 |
| [listing-04-03](examples/listing-04-03) | 소유권이 뭔가요? | 예제 4-3: 소유권, 스코프가 주석으로 표시된 함수 | 출력 없음 |
| [listing-04-04](examples/listing-04-04) | 소유권이 뭔가요? | 예제 4-4: 반환 값으로 일어나는 소유권 이동 | 출력 없음 |
| [listing-04-05](examples/listing-04-05) | 소유권이 뭔가요? | 예제 4-5: 매개변수의 소유권을 되돌려주는 방법 | 출력 없음 |
| [listing-04-06](examples/listing-04-06) | 참조와 대여 | 예제 4-6: 빌린 값을 수정해 보는 코드 | 의도된 컴파일 에러 |
| [listing-04-07](examples/listing-04-07) | 슬라이스 | 예제 4-7: `String` 매개변수의 바이트 인덱스 값을 반환하는 `first_word` 함수 | 출력 없음 |
| [listing-04-08](examples/listing-04-08) | 슬라이스 | 예제 4-8: `first_word` 함수의 결과를 저장했으나, 이후에 `String`의 내용물이 변경된 상황 | 출력 없음 |
| [listing-04-09](examples/listing-04-09) | 슬라이스 | 예제 4-9: 매개변수 `s`를 문자열 슬라이스 타입으로 변경하여 `first_word` 함수 개선하기 | 출력 없음 |
| [no-listing-01-can-mutate-string](examples/no-listing-01-can-mutate-string) | 소유권이 뭔가요? |  | 출력 없음 |
| [no-listing-02-string-scope](examples/no-listing-02-string-scope) | 소유권이 뭔가요? |  | 출력 없음 |
| [no-listing-03-string-move](examples/no-listing-03-string-move) | 소유권이 뭔가요? |  | 출력 없음 |
| [no-listing-04-cant-use-after-move](examples/no-listing-04-cant-use-after-move) | 소유권이 뭔가요? |  | 의도된 컴파일 에러 |
| [no-listing-05-clone](examples/no-listing-05-clone) | 소유권이 뭔가요? |  | 출력 없음 |
| [no-listing-06-copy](examples/no-listing-06-copy) | 소유권이 뭔가요? |  | 출력 없음 |
| [no-listing-07-reference](examples/no-listing-07-reference) | 참조와 대여 |  | 출력 없음 |
| [no-listing-08-reference-with-annotations](examples/no-listing-08-reference-with-annotations) | 참조와 대여 |  | 출력 없음 |
| [no-listing-09-fixes-listing-04-06](examples/no-listing-09-fixes-listing-04-06) | 참조와 대여 |  | 출력 없음 |
| [no-listing-10-multiple-mut-not-allowed](examples/no-listing-10-multiple-mut-not-allowed) | 참조와 대여 |  | 의도된 컴파일 에러 |
| [no-listing-11-muts-in-separate-scopes](examples/no-listing-11-muts-in-separate-scopes) | 참조와 대여 |  | 출력 없음 |
| [no-listing-12-immutable-and-mutable-not-allowed](examples/no-listing-12-immutable-and-mutable-not-allowed) | 참조와 대여 |  | 의도된 컴파일 에러 |
| [no-listing-13-reference-scope-ends](examples/no-listing-13-reference-scope-ends) | 참조와 대여 |  | 출력 없음 |
| [no-listing-14-dangling-reference](examples/no-listing-14-dangling-reference) | 참조와 대여 |  | 의도된 컴파일 에러 |
| [no-listing-15-dangling-reference-annotated](examples/no-listing-15-dangling-reference-annotated) | 참조와 대여 |  | 출력 없음 |
| [no-listing-16-no-dangle](examples/no-listing-16-no-dangle) | 참조와 대여 |  | 출력 없음 |
| [no-listing-17-slice](examples/no-listing-17-slice) | 슬라이스 |  | 출력 없음 |
| [no-listing-18-first-word-slice](examples/no-listing-18-first-word-slice) | 슬라이스 |  | 출력 없음 |
| [no-listing-19-slice-error](examples/no-listing-19-slice-error) | 슬라이스 |  | 의도된 컴파일 에러 |

## OSTEP 연결

- OSTEP 14 Interlude: Memory API — malloc/free 버그 ↔ 소유권·Drop (로드맵 2단계 내용이지만 소유권과 가장 맞닿아 여기 둠)
- 자료: [ostep/](ostep/) (README, 예제, 문제·정답, Homework)
- 이 장 Rust 공부가 끝난 뒤 같은 세션 흐름(범위 → 설명 → 문제 3~4개 → 피드백 → 3줄 요약)으로 진행한다.

## 3줄 요약

1. 
2. 
3. 
