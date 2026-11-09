# 15장. 스마트 포인터

## 절 목차

- [스마트 포인터](https://doc.rust-kr.org/ch15-00-smart-pointers.html)
- [`Box<T>`를 사용하여 힙에 있는 데이터 가리키기](https://doc.rust-kr.org/ch15-01-box.html)
- [`Deref` 트레이트로 스마트 포인터를 보통의 참조자처럼 취급하기](https://doc.rust-kr.org/ch15-02-deref.html)
- [`Drop` 트레이트로 메모리 정리 코드 실행하기](https://doc.rust-kr.org/ch15-03-drop.html)
- [`Rc<T>`, 참조 카운트 스마트 포인터](https://doc.rust-kr.org/ch15-04-rc.html)
- [`RefCell<T>`와 내부 가변성 패턴](https://doc.rust-kr.org/ch15-05-interior-mutability.html)
- [순환 참조는 메모리 누수를 발생시킬 수 있습니다](https://doc.rust-kr.org/ch15-06-reference-cycles.html)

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
| [listing-15-01](examples/listing-15-01) | `Box<T>`를 사용하여 힙에 있는 데이터 가리키기 | 예제 15-1: 박스를 사용하여 `i32` 값을 힙에 저장하기 | 출력 없음 |
| [listing-15-02](examples/listing-15-02) | `Box<T>`를 사용하여 힙에 있는 데이터 가리키기 | 예제 15-2: `i32` 값의 콘스 리스트 데이터 구조를 표현하는 열거형 정의에 대한 첫 번째 시도 | 출력 없음 |
| [listing-15-03](examples/listing-15-03) | `Box<T>`를 사용하여 힙에 있는 데이터 가리키기 | 예제 15-3: `List` 열거형을 이용하여 리스트 `1, 2, 3` 저장하기 | 의도된 컴파일 에러 |
| [listing-15-05](examples/listing-15-05) | `Box<T>`를 사용하여 힙에 있는 데이터 가리키기 | 예제 15-5: 알려진 크기를 갖도록 하기 위해 `Box<T>`를 이용한 `List` 정의 | 출력 없음 |
| [listing-15-06](examples/listing-15-06) | `Deref` 트레이트로 스마트 포인터를 보통의 참조자처럼 취급하기 | 예제 15-6: 역참조 연산자를 사용하여 `i32` 값에 대한 참조자 따라가기 | 출력 없음 |
| [listing-15-07](examples/listing-15-07) | `Deref` 트레이트로 스마트 포인터를 보통의 참조자처럼 취급하기 | 예제 15-7: `Box<i32>`에 역참조 연산자 사용하기 | 출력 없음 |
| [listing-15-08](examples/listing-15-08) | `Deref` 트레이트로 스마트 포인터를 보통의 참조자처럼 취급하기 | 예제 15-8: `MyBox<T>` 타입 정의하기 | 출력 없음 |
| [listing-15-09](examples/listing-15-09) | `Deref` 트레이트로 스마트 포인터를 보통의 참조자처럼 취급하기 | 예제 15-9: 참조자와 `Box<T>`에 사용되었던 방식 그대로 `MyBox<T>` 사용 시도하기 | 의도된 컴파일 에러 |
| [listing-15-10](examples/listing-15-10) | `Deref` 트레이트로 스마트 포인터를 보통의 참조자처럼 취급하기 | 예제 15-10: `MyBox<T>`에 대한 `Deref` 구현하기 | 출력 없음 |
| [listing-15-11](examples/listing-15-11) | `Deref` 트레이트로 스마트 포인터를 보통의 참조자처럼 취급하기 | 예제 15-11: `&str` 타입의 `name` 매개변수를 갖는 `hello` 함수 | 출력 없음 |
| [listing-15-12](examples/listing-15-12) | `Deref` 트레이트로 스마트 포인터를 보통의 참조자처럼 취급하기 | 예제 15-12: 역참조 강제 변환에 의해 작동되는, `MyBox<String>` 값에 대한 참조자로 `hello` 호출하기 | 출력 없음 |
| [listing-15-13](examples/listing-15-13) | `Deref` 트레이트로 스마트 포인터를 보통의 참조자처럼 취급하기 | 예제 15-13: 러스트에 역참조 강제 변환이 없었을 경우 작성했어야 할 코드 | 출력 없음 |
| [listing-15-14](examples/listing-15-14) | `Drop` 트레이트로 메모리 정리 코드 실행하기 | 예제 15-14: 메모리 정리 코드를 집어넣게 될 `Drop` 트레이트를 구현한 `CustomSmartPointer` 구조체 | 정상 |
| [listing-15-15](examples/listing-15-15) | `Drop` 트레이트로 메모리 정리 코드 실행하기 | 예제 15-15: 메모리를 일찍 정리하기 위한 `Drop` 트레이트의 `drop` 메서드의 수동 호출 시도하기 | 의도된 컴파일 에러 |
| [listing-15-16](examples/listing-15-16) | `Drop` 트레이트로 메모리 정리 코드 실행하기 | 예제 15-16: `std::mem::drop`을 호출하여 값이 스코프를 벗어나기 전에 명시적으로 버리기 | 정상 |
| [listing-15-17](examples/listing-15-17) | `Rc<T>`, 참조 카운트 스마트 포인터 | 예제 15-17: `Box<T>`를 이용한 두 리스트가 세 번째 리스트에 대한 소유권을 공유하는 시도는 허용되지 않음을 보이는 예 | 의도된 컴파일 에러 |
| [listing-15-18](examples/listing-15-18) | `Rc<T>`, 참조 카운트 스마트 포인터 | 예제 15-18: `Rc<T>`를 이용하는 `List` 정의 | 출력 없음 |
| [listing-15-19](examples/listing-15-19) | `Rc<T>`, 참조 카운트 스마트 포인터 | 예제 15-19: Printing the reference count | 정상 |
| [listing-15-20](examples/listing-15-20) | `RefCell<T>`와 내부 가변성 패턴 | 예제 15-20: 어떤 값이 최댓값에 얼마나 근접하는지를 추적하고 특정 수준에 값이 있으면 경고해 주는 라이브러리 | 출력 없음 |
| [listing-15-21](examples/listing-15-21) | `RefCell<T>`와 내부 가변성 패턴 | 예제 15-21: 대여 검사기가 허용하지 않는 `MockMessenger` 구현 시도 | 의도된 컴파일 에러 |
| [listing-15-22](examples/listing-15-22) | `RefCell<T>`와 내부 가변성 패턴 | 예제 15-22: `RefCell<T>`를 사용하여 바깥쪽에서는 불변으로 간주되는 한편 내부 값 변경하기 | 출력 없음 |
| [listing-15-23](examples/listing-15-23) | `RefCell<T>`와 내부 가변성 패턴 | 예제 15-23: 두 개의 가변 참조자를 같은 스코프에서 만들어서 `RefCell<T>`이 패닉을 일으키는 것을 보기 | 런타임 panic |
| [listing-15-24](examples/listing-15-24) | `RefCell<T>`와 내부 가변성 패턴 | 예제 15-24: `Rc<RefCell<i32>>`를 사용하여 변경 가능한 `List` 생성하기 | 정상 |
| [listing-15-25](examples/listing-15-25) | 순환 참조는 메모리 누수를 발생시킬 수 있습니다 | 예제 15-25: `RefCell<T>`를 가지고 있어서 `Cons` 배리언트가 참조하는 것을 변경할 수 있는 cons 리스트 정의 | 출력 없음 |
| [listing-15-26](examples/listing-15-26) | 순환 참조는 메모리 누수를 발생시킬 수 있습니다 | 예제 15-26: 두 개의 `List` 값이 서로를 가리키는 순환 참조 생성하기 | 정상 |
| [listing-15-27](examples/listing-15-27) | 순환 참조는 메모리 누수를 발생시킬 수 있습니다 |  | 출력 없음 |
| [listing-15-28](examples/listing-15-28) | 순환 참조는 메모리 누수를 발생시킬 수 있습니다 |  | 출력 없음 |
| [listing-15-29](examples/listing-15-29) | 순환 참조는 메모리 누수를 발생시킬 수 있습니다 | 예제 15-29: 내부 스코프에서 `branch`를 만들고 강한 참조 카운트와 약한 참조 카운트 시험하기 | 출력 없음 |
| [no-listing-01-cant-borrow-immutable-as-mutable](examples/no-listing-01-cant-borrow-immutable-as-mutable) | `RefCell<T>`와 내부 가변성 패턴 |  | 의도된 컴파일 에러 |
| [output-only-01-comparing-to-reference](examples/output-only-01-comparing-to-reference) | `Deref` 트레이트로 스마트 포인터를 보통의 참조자처럼 취급하기 |  | 의도된 컴파일 에러 |

## OSTEP 연결

- OSTEP 13 Address Spaces + 17 Free-Space Management — Box와 heap, free list
- 자료: [ostep/](ostep/) (README, 예제, 문제·정답, Homework)
- 이 장 Rust 공부가 끝난 뒤 같은 세션 흐름(범위 → 설명 → 문제 3~4개 → 피드백 → 3줄 요약)으로 진행한다.

## 3줄 요약

1. 
2. 
3. 
