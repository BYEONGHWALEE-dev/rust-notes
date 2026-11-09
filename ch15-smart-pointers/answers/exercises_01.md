# 과제 01 모범 답안 — `send`를 `&mut self`로 바꿔 보기

> 검증: 미실행 (Rust 미설치 상태에서 작성. `cd exercises/01_messenger_mut_self && cargo test`로 확인할 것)

## TODO 1: impl만 `&mut self`로 바꾼 경우

```rust
impl Messenger for MockMessenger {
    fn send(&mut self, message: &str) {   // 바꾼 줄
        self.sent_messages.push(String::from(message));
    }
}
```

예상 에러: `error[E0053]: method `send` has an incompatible type for trait`

- 핵심 문구: `types differ in mutability`
- 트레이트 쪽 `fn send(&self, msg: &str);`과 impl 쪽 `fn send(&mut self, ...)`가 함께 표시된다.
- 기대한 시그니처 `fn(&tests::MockMessenger, &str)`와 실제 시그니처 `fn(&mut tests::MockMessenger, &str)`이 나란히 나온다. 이 부분의 표기는 rustc 버전마다 조금 다르다(예: `expected fn pointer` / `expected signature`).

트레이트를 구현할 때는 메서드 시그니처가 트레이트 정의와 정확히 같아야 한다. `&self`와 `&mut self`는 서로 다른 타입이다.

## TODO 2: 트레이트까지 `&mut self`로 바꾼 경우

```rust
pub trait Messenger {
    fn send(&mut self, msg: &str);
}
```

이번에는 테스트 코드가 아니라 `LimitTracker::set_value`에서 에러가 난다.

```
error[E0596]: cannot borrow `*self.messenger` as mutable, as it is behind a `&` reference
```

- `self.messenger.send(...)`를 호출하는 세 곳에서 각각 같은 에러가 난다.
- `LimitTracker`는 `messenger: &'a T`, 즉 불변 참조자만 들고 있다. 그래서 `&mut self`를 요구하는 `send`를 부를 수 없다.

이걸 고치려면 `LimitTracker`의 필드와 `new`의 매개변수까지 `&'a mut T`로 바꿔야 한다. 그러면 결국 테스트 하나 때문에 라이브러리 공개 API(트레이트와 `LimitTracker`)를 바꾸게 된다. 실제 이메일·문자 전송 구현체는 보낸 메시지를 기록할 필요가 없으니 `&mut`가 필요 없다. 원문이 이 방법을 "받아들일 수 없다"고 한 이유가 이것이다.

## TODO 3: `&self`를 유지한 채 통과시키기 (예제 15-22)

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct MockMessenger {
        sent_messages: RefCell<Vec<String>>,
    }

    impl MockMessenger {
        fn new() -> MockMessenger {
            MockMessenger {
                sent_messages: RefCell::new(vec![]),
            }
        }
    }

    impl Messenger for MockMessenger {
        fn send(&self, message: &str) {
            self.sent_messages.borrow_mut().push(String::from(message));
        }
    }

    #[test]
    fn it_sends_an_over_75_percent_warning_message() {
        let mock_messenger = MockMessenger::new();
        let mut limit_tracker = LimitTracker::new(&mock_messenger, 100);

        limit_tracker.set_value(80);

        assert_eq!(mock_messenger.sent_messages.borrow().len(), 1);
    }
}
```

## 해설

- 바깥에서는 `&self`(불변)처럼 보이지만 안쪽 `Vec`은 바꿀 수 있다. 이것이 내부 가변성이다. 대여 규칙 검사는 컴파일 타임이 아니라 `borrow_mut()`를 호출하는 런타임에 일어난다.
- 바꾼 것은 `#[cfg(test)]` 안의 mock뿐이다. 라이브러리 API는 그대로 남는다.
- 대가: 같은 스코프에서 `borrow_mut()`를 두 번 겹쳐 쓰면 컴파일은 되지만 런타임에 `already borrowed: BorrowMutError` 패닉이 난다(예제 15-23).
