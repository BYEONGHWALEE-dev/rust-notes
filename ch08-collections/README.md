# 08장. 일반적인 컬렉션

## 절 목차

- [일반적인 컬렉션](https://doc.rust-kr.org/ch08-00-common-collections.html)
- [벡터에 여러 값의 목록 저장하기](https://doc.rust-kr.org/ch08-01-vectors.html)
- [문자열에 UTF-8 텍스트 저장하기](https://doc.rust-kr.org/ch08-02-strings.html)
- [해시맵에 서로 연관된 키와 값 저장하기](https://doc.rust-kr.org/ch08-03-hash-maps.html)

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
| [listing-08-01](examples/listing-08-01) | 벡터에 여러 값의 목록 저장하기 | 예제 8-1: `i32` 타입의 값을 가질 수 있는 비어있는 새 벡터 생성 | 출력 없음 |
| [listing-08-02](examples/listing-08-02) | 벡터에 여러 값의 목록 저장하기 | 예제 8-2: 값을 저장하고 있는 새로운 벡터 생성하기 | 출력 없음 |
| [listing-08-03](examples/listing-08-03) | 벡터에 여러 값의 목록 저장하기 | 예제 8-3: `push` 메서드를 사용하여 벡터에 값을 추가하기 | 출력 없음 |
| [listing-08-04](examples/listing-08-04) | 벡터에 여러 값의 목록 저장하기 | 예제 8-4: 인덱스 문법 혹은 `get` 메서드를 사용하여 벡터 내의 아이템에 접근하기 | 출력 없음 |
| [listing-08-05](examples/listing-08-05) | 벡터에 여러 값의 목록 저장하기 | 예제 8-5: 5개의 요소를 가진 벡터에 100 인덱스에 있는 요소에 접근하기 | 출력 없음 |
| [listing-08-06](examples/listing-08-06) | 벡터에 여러 값의 목록 저장하기 | 예제 8-6: 아이템의 참조자를 가지고 있는 상태에서 벡터에 새로운 요소 추가 시도하기 | 의도된 컴파일 에러 |
| [listing-08-07](examples/listing-08-07) | 벡터에 여러 값의 목록 저장하기 | 예제 8-7: `for` 루프로 벡터의 요소들에 대해 반복하여 각 요소를 출력하기 | 출력 없음 |
| [listing-08-08](examples/listing-08-08) | 벡터에 여러 값의 목록 저장하기 | 예제 8-8: 벡터의 요소에 대한 가변 참조자로 반복하기 | 출력 없음 |
| [listing-08-09](examples/listing-08-09) | 벡터에 여러 값의 목록 저장하기 | 예제 8-9: 열거형을 정의하여 벡터 내에 다른 타입의 데이터를 담을 수 있도록 하기 | 출력 없음 |
| [listing-08-10](examples/listing-08-10) | 벡터에 여러 값의 목록 저장하기 | 예제 8-10: 벡터와 요소들이 버려지는 위치를 표시 | 출력 없음 |
| [listing-08-11](examples/listing-08-11) | 문자열에 UTF-8 텍스트 저장하기 | 예제 8-11: 비어있는 새로운 `String` 생성하기 | 출력 없음 |
| [listing-08-12](examples/listing-08-12) | 문자열에 UTF-8 텍스트 저장하기 | 예제 8-12: `to_string` 메서드를 사용하여 문자열 리터럴로부터 `String` 생성하기 | 출력 없음 |
| [listing-08-13](examples/listing-08-13) | 문자열에 UTF-8 텍스트 저장하기 | 예제 8-13: `String::from` 함수를 사용하여 문자열 리터럴로부터 `String` 생성하기 | 출력 없음 |
| [listing-08-14](examples/listing-08-14) | 문자열에 UTF-8 텍스트 저장하기 | 예제 8-14: 문자열에 다양한 언어로 인사말 저장하기 | 출력 없음 |
| [listing-08-15](examples/listing-08-15) | 문자열에 UTF-8 텍스트 저장하기 | 예제 8-15: `push_str` 메서드를 사용하여 `String`에 문자열 슬라이스 추가하기 | 출력 없음 |
| [listing-08-16](examples/listing-08-16) | 문자열에 UTF-8 텍스트 저장하기 | 예제 8-16: 문자열 슬라이스를 `String`에 붙인 이후에 문자열 슬라이스를 사용하기 | 출력 없음 |
| [listing-08-17](examples/listing-08-17) | 문자열에 UTF-8 텍스트 저장하기 | 예제 8-17: `push`를 사용하여 `String` 값에 한 글자 추가하기 | 출력 없음 |
| [listing-08-18](examples/listing-08-18) | 문자열에 UTF-8 텍스트 저장하기 | 예제 8-18: `+` 연산자를 사용하여 두 `String` 값을 하나의 새로운 `String` 값으로 조합하기 | 출력 없음 |
| [listing-08-19](examples/listing-08-19) | 문자열에 UTF-8 텍스트 저장하기 | 예제 8-19: 문자열에 인덱싱 문법을 사용하는 시도 | 의도된 컴파일 에러 |
| [listing-08-20](examples/listing-08-20) | 해시맵에 서로 연관된 키와 값 저장하기 | 예제 8-20: 새로운 해시맵을 생성하여 몇 개의 키와 값을 집어넣기 | 출력 없음 |
| [listing-08-21](examples/listing-08-21) | 해시맵에 서로 연관된 키와 값 저장하기 | 예제 8-23: 해시맵 내에 저장된 블루 팀의 점수 접근하기 | 출력 없음 |
| [listing-08-22](examples/listing-08-22) | 해시맵에 서로 연관된 키와 값 저장하기 | 예제 8-22: 키와 값이 삽입되는 순간 이들이 해시맵의 소유가 되는 것을 보여주는 예 | 출력 없음 |
| [listing-08-23](examples/listing-08-23) | 해시맵에 서로 연관된 키와 값 저장하기 | 예제 8-23: 특정한 키로 저장된 값을 덮어쓰기 | 출력 없음 |
| [listing-08-24](examples/listing-08-24) | 해시맵에 서로 연관된 키와 값 저장하기 | 예제 8-24: `entry` 메서드를 이용하여 어떤 키가 값을 이미 갖고 있지 않을 경우에만 추가하기 | 출력 없음 |
| [listing-08-25](examples/listing-08-25) | 해시맵에 서로 연관된 키와 값 저장하기 | 예제 8-25: 단어와 횟수를 저장하는 해시맵을 사용하여 단어의 등장 횟수 세기 | 출력 없음 |
| [no-listing-01-concat-multiple-strings](examples/no-listing-01-concat-multiple-strings) | 문자열에 UTF-8 텍스트 저장하기 |  | 출력 없음 |
| [no-listing-02-format](examples/no-listing-02-format) | 문자열에 UTF-8 텍스트 저장하기 |  | 출력 없음 |
| [no-listing-03-iterate-over-hashmap](examples/no-listing-03-iterate-over-hashmap) | 해시맵에 서로 연관된 키와 값 저장하기 |  | 출력 없음 |
| [output-only-01-not-char-boundary](examples/output-only-01-not-char-boundary) | 문자열에 UTF-8 텍스트 저장하기 |  | 런타임 panic |

## OSTEP 연결

- OSTEP 7 Scheduling: Introduction — VecDeque로 FIFO/SJF/STCF/RR 시뮬레이터
- 자료: [ostep/](ostep/) (README, 예제, 문제·정답, Homework)
- 이 장 Rust 공부가 끝난 뒤 같은 세션 흐름(범위 → 설명 → 문제 3~4개 → 피드백 → 3줄 요약)으로 진행한다.

## 3줄 요약

1. 
2. 
3. 
