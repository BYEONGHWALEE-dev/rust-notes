# 17장. 러스트의 객체 지향 프로그래밍 기능들

## 절 목차

- [러스트의 객체 지향 프로그래밍 기능들](https://doc.rust-kr.org/ch17-00-oop.html)
- [객체 지향 언어의 특성](https://doc.rust-kr.org/ch17-01-what-is-oo.html)
- [트레이트 객체를 사용하여 다른 타입의 값 허용하기](https://doc.rust-kr.org/ch17-02-trait-objects.html)
- [객체 지향 디자인 패턴 구현하기](https://doc.rust-kr.org/ch17-03-oo-design-patterns.html)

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
| [listing-17-01](examples/listing-17-01) | 객체 지향 언어의 특성 | 예제 17-1: 컬렉션 내의 정수 아이템들과 그의 평균값을 관리하는 `AveragedCollection` 구조체 | 출력 없음 |
| [listing-17-02](examples/listing-17-02) | 객체 지향 언어의 특성 | 예제 17-2: `AveragedCollection`의 공개 메서드 `add`, `remove`, 그리고 `average`의 구현 | 출력 없음 |
| [listing-17-03](examples/listing-17-03) | 트레이트 객체를 사용하여 다른 타입의 값 허용하기 | 예제 17-3: `Draw` 트레이트의 정의 | 출력 없음 |
| [listing-17-04](examples/listing-17-04) | 트레이트 객체를 사용하여 다른 타입의 값 허용하기 | 예제 17-4: `Draw` 트레이트를 구현하는 트레이트 객체들의 벡터 `components`를 필드로 가지고 있는 `Screen` 구조체의 정의 | 출력 없음 |
| [listing-17-05](examples/listing-17-05) | 트레이트 객체를 사용하여 다른 타입의 값 허용하기 | 예제 17-5: 각 컴포넌트에 대해 `draw` 메서드를 호출하는 `Screen`의 `run` 메서드 | 출력 없음 |
| [listing-17-06](examples/listing-17-06) | 트레이트 객체를 사용하여 다른 타입의 값 허용하기 | 예제 17-6: 제네릭과 트레이트 바운드를 사용한 `Screen` 구조체와 `run` 메서드의 대체 구현 | 출력 없음 |
| [listing-17-07](examples/listing-17-07) | 트레이트 객체를 사용하여 다른 타입의 값 허용하기 | 예제 17-7: `Draw` 트레이트를 구현하는 `Button` 구조체 | 출력 없음 |
| [listing-17-08](examples/listing-17-08) | 트레이트 객체를 사용하여 다른 타입의 값 허용하기 | 예제 17-8: `gui`를 사용하고 `Draw` 트레이트를 `SelectBox` 구조체에 구현한 또 다른 크레이트 | 출력 없음 |
| [listing-17-09](examples/listing-17-09) | 트레이트 객체를 사용하여 다른 타입의 값 허용하기 | 예제 17-9: 트레이트 객체를 사용하여 동일한 트레이트를 구현하는 서로 다른 타입들의 값 저장하기 | 출력 없음 |
| [listing-17-10](examples/listing-17-10) | 트레이트 객체를 사용하여 다른 타입의 값 허용하기 | 예제 17-10: 트레이트 객체의 트레이트를 구현하지 않은 타입의 사용 시도 | 의도된 컴파일 에러 |
| [listing-17-11](examples/listing-17-11) | 객체 지향 디자인 패턴 구현하기 | 예제 17-11: `blog` 크레이트에 원하는 요구 동작을 보여주는 코드 | 출력 없음 |
| [listing-17-12](examples/listing-17-12) | 객체 지향 디자인 패턴 구현하기 | 예제 17-12: `Post` 구조체, 새로운 `Post` 인스턴스를 만드는 `new` 함수, `State` 트레이트, 그리고 `Draft` 구조체의 정의 | 출력 없음 |
| [listing-17-13](examples/listing-17-13) | 객체 지향 디자인 패턴 구현하기 | 예제 17-13: `content`에 텍스트를 추가하기 위한 `add_text` 메서드 구현하기 | 출력 없음 |
| [listing-17-14](examples/listing-17-14) | 객체 지향 디자인 패턴 구현하기 | 예제 17-14: 항상 비어있는 문자열 슬라이스를 반환하는 `Post`의 `content` 메서드에 대한 껍데기 구현 | 출력 없음 |
| [listing-17-15](examples/listing-17-15) | 객체 지향 디자인 패턴 구현하기 | 예제 17-15: `Post`와 `State` 트레이트에 `request_review` 메서드를 구현하기 | 출력 없음 |
| [listing-17-16](examples/listing-17-16) | 객체 지향 디자인 패턴 구현하기 | 예제 17-16: `Post`와 `State` 트레이트에 `approve` 메서드 구현하기 | 출력 없음 |
| [listing-17-17](examples/listing-17-17) | 객체 지향 디자인 패턴 구현하기 | 예제 17-17: `Post`의 `content` 메서드가 `State`의 `content` 메서드에게 위임하도록 업데이트하기 | 출력 없음 |
| [listing-17-18](examples/listing-17-18) | 객체 지향 디자인 패턴 구현하기 | 예제 17-18: `State` 트레이트에 `content` 메서드 추가하기 | 출력 없음 |
| [listing-17-19](examples/listing-17-19) | 객체 지향 디자인 패턴 구현하기 | 예제 17-19: `content` 메서드가 있는 `Post`와 `content` 메서드가 없는 `DraftPost` | 출력 없음 |
| [listing-17-20](examples/listing-17-20) | 객체 지향 디자인 패턴 구현하기 | 예제 17-20: `DraftPost`의 `request_review`를 호출하여 생성되는 `PendingReviewPost` 및 `PendingReviewPost`를 게시된 `Post`로 전환하는 `approve` 메서드 | 출력 없음 |
| [listing-17-21](examples/listing-17-21) | 객체 지향 디자인 패턴 구현하기 | 예제 17-21: 새로운 블로그 게시물 작업 흐름 구현을 사용하기 위한 `main` 수정 | 출력 없음 |

## 3줄 요약

1. 
2. 
3. 
