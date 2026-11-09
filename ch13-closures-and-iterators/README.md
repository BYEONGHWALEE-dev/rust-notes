# 13장. 함수형 언어의 특성: 반복자와 클로저

## 절 목차

- [함수형 언어의 특성: 반복자와 클로저](https://doc.rust-kr.org/ch13-00-functional-features.html)
- [클로저: 자신의 환경을 캡처하는 익명 함수](https://doc.rust-kr.org/ch13-01-closures.html)
- [반복자로 일련의 아이템들 처리하기](https://doc.rust-kr.org/ch13-02-iterators.html)
- [I/O 프로젝트 개선하기](https://doc.rust-kr.org/ch13-03-improving-our-io-project.html)
- [성능 비교하기: 루프 vs. 반복자](https://doc.rust-kr.org/ch13-04-performance.html)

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
| [listing-12-23-reproduced](examples/listing-12-23-reproduced) | I/O 프로젝트 개선하기 | 예제 13-17: 예제 12-23의 `Config::build` 함수 재현 | 출력 없음 |
| [listing-12-24-reproduced](examples/listing-12-24-reproduced) | I/O 프로젝트 개선하기 |  | 출력 없음 |
| [listing-13-01](examples/listing-13-01) | 클로저: 자신의 환경을 캡처하는 익명 함수 | 예제 13-1: 셔츠 회사 증정 상황 | 정상 |
| [listing-13-02](examples/listing-13-02) | 클로저: 자신의 환경을 캡처하는 익명 함수 | 예제 13-2: 클로저에 매개변수와 반환 값의 타입을 추가적으로 명시하기 | 출력 없음 |
| [listing-13-03](examples/listing-13-03) | 클로저: 자신의 환경을 캡처하는 익명 함수 | 예제 13-3: 두 개의 다른 타입에 대해 타입이 추론되는 클로저 호출 시도하기 | 의도된 컴파일 에러 |
| [listing-13-04](examples/listing-13-04) | 클로저: 자신의 환경을 캡처하는 익명 함수 | 예제 13-4: 불변 참조자를 캡처하는 클로저의 정의와 호출 | 정상 |
| [listing-13-05](examples/listing-13-05) | 클로저: 자신의 환경을 캡처하는 익명 함수 | 예제 13-5: 가변 참조자를 캡처하는 클로저의 정의와 호출 | 정상 |
| [listing-13-06](examples/listing-13-06) | 클로저: 자신의 환경을 캡처하는 익명 함수 | 예제 13-6: 스레드에 대한 클로저가 `list`의 소유권을 갖도록 `move` 사용하기 | 출력 없음 |
| [listing-13-07](examples/listing-13-07) | 클로저: 자신의 환경을 캡처하는 익명 함수 | 예제 13-7: `sort_by_key`를 사용하여 너비로 사각형 정렬하기 | 정상 |
| [listing-13-08](examples/listing-13-08) | 클로저: 자신의 환경을 캡처하는 익명 함수 | 예제 13-8: `FnOnce` 클로저를 `sort_by_key`에 사용 시도하기 | 의도된 컴파일 에러 |
| [listing-13-09](examples/listing-13-09) | 클로저: 자신의 환경을 캡처하는 익명 함수 | 예제 13-9: `FnMut` 클로저를 `sort_by_key`에 사용하는 것은 허용됩니다 | 출력 없음 |
| [listing-13-10](examples/listing-13-10) | 반복자로 일련의 아이템들 처리하기 | 예제 13-10: 반복자 생성하기 | 출력 없음 |
| [listing-13-11](examples/listing-13-11) | 반복자로 일련의 아이템들 처리하기 | 예제 13-11: `for` 루프에서 반복자 사용하기 | 출력 없음 |
| [listing-13-12](examples/listing-13-12) | 반복자로 일련의 아이템들 처리하기 | 예제 13-12: 반복자의 `next` 메서드 호출하기 | 출력 없음 |
| [listing-13-13](examples/listing-13-13) | 반복자로 일련의 아이템들 처리하기 | 예제 13-13: `sum` 메서드를 호출하여 반복자의 모든 아이템에 대한 합계 구하기 | 출력 없음 |
| [listing-13-14](examples/listing-13-14) | 반복자로 일련의 아이템들 처리하기 | 예제 13-14: 반복자 어댑터 `map`을 호출하여 새로운 반복자 생성하기 | 정상 |
| [listing-13-15](examples/listing-13-15) | 반복자로 일련의 아이템들 처리하기 | 예제 13-15: `map`을 호출하여 새로운 반복자를 생성한 다음 `collect` 메서드를 호출하여 이 반복자를 소비하고 새로운 벡터 생성하기 | 출력 없음 |
| [listing-13-16](examples/listing-13-16) | 반복자로 일련의 아이템들 처리하기 | 예제 13-16: `shoe_size`를 캡처하는 클로저로 `filter` 메서드 사용하기 | 출력 없음 |
| [listing-13-18](examples/listing-13-18) | I/O 프로젝트 개선하기 | 예제 13-18: `env::args`의 반환 값을 `Config::build`로 넘기기 | 출력 없음 |
| [listing-13-19](examples/listing-13-19) | I/O 프로젝트 개선하기 | 예제 13-19: 반복자를 받도록 `Config::build`의 시그니처 업데이트하기 | 출력 없음 |
| [listing-13-20](examples/listing-13-20) | I/O 프로젝트 개선하기 | 예제 13-20: 반복자 메서드를 사용하여 `Config::build`의 본문 변경하기 | 출력 없음 |
| [listing-13-22](examples/listing-13-22) | I/O 프로젝트 개선하기 | 예제 13-22: `search` 함수 구현에서 반복자 어댑터 메서드 사용하기 | 출력 없음 |

## 3줄 요약

1. 
2. 
3. 
