// 과제 01 — 15.5 `RefCell<T>`와 내부 가변성 패턴
// 출발점: 예제 15-21 그대로다. 지금 상태로 `cargo test`하면 E0596이 난다.
//
// TODO 1: 에러 메시지가 제안하는 대로 아래 `impl Messenger for MockMessenger`의
//         `fn send(&self, ...)`를 `fn send(&mut self, ...)`로만 바꾸고 `cargo test`.
//         어떤 에러가 나는지, 에러 코드와 "어느 시그니처끼리 안 맞는다"는 문구를 기록한다.
// TODO 2: 이번에는 트레이트 정의의 `fn send(&self, ...)`까지 `&mut self`로 바꾼다.
//         다음에는 어디서 어떤 에러가 나는지 기록한다.
// TODO 3: 두 시도가 왜 "받아들일 수 없는" 해법인지 한 줄로 정리하고,
//         원래 시그니처(`&self`)를 유지한 채 테스트를 통과시켜 본다.

pub trait Messenger {
    fn send(&self, msg: &str);
}

pub struct LimitTracker<'a, T: Messenger> {
    messenger: &'a T,
    value: usize,
    max: usize,
}

impl<'a, T> LimitTracker<'a, T>
where
    T: Messenger,
{
    pub fn new(messenger: &'a T, max: usize) -> LimitTracker<'a, T> {
        LimitTracker {
            messenger,
            value: 0,
            max,
        }
    }

    pub fn set_value(&mut self, value: usize) {
        self.value = value;

        let percentage_of_max = self.value as f64 / self.max as f64;

        if percentage_of_max >= 1.0 {
            self.messenger.send("Error: You are over your quota!");
        } else if percentage_of_max >= 0.9 {
            self.messenger
                .send("Urgent warning: You've used up over 90% of your quota!");
        } else if percentage_of_max >= 0.75 {
            self.messenger
                .send("Warning: You've used up over 75% of your quota!");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockMessenger {
        sent_messages: Vec<String>,
    }

    impl MockMessenger {
        fn new() -> MockMessenger {
            MockMessenger {
                sent_messages: vec![],
            }
        }
    }

    impl Messenger for MockMessenger {
        fn send(&self, message: &str) {
            self.sent_messages.push(String::from(message));
        }
    }

    #[test]
    fn it_sends_an_over_75_percent_warning_message() {
        let mock_messenger = MockMessenger::new();
        let mut limit_tracker = LimitTracker::new(&mock_messenger, 100);

        limit_tracker.set_value(80);

        assert_eq!(mock_messenger.sent_messages.len(), 1);
    }
}
