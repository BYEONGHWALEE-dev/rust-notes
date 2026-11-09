# 과제 04 모범 답안 — 열거형으로 구현하기

> 검증: 미실행 (Rust 미설치 상태에서 작성. 과제 디렉토리에서 `cargo run`으로 확인할 것)

## lib.rs (기본 흐름 + 과제 01~03 요구사항 포함)

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Draft,
    PendingReview { approvals: u32 },
    Published,
}

pub struct Post {
    state: State,
    content: String,
}

impl Post {
    pub fn new() -> Post {
        Post {
            state: State::Draft,
            content: String::new(),
        }
    }

    pub fn add_text(&mut self, text: &str) {
        if self.state == State::Draft {
            self.content.push_str(text);
        }
    }

    pub fn content(&self) -> &str {
        match self.state {
            State::Published => self.content.as_str(),
            _ => "",
        }
    }

    pub fn request_review(&mut self) {
        if self.state == State::Draft {
            self.state = State::PendingReview { approvals: 0 };
        }
    }

    pub fn approve(&mut self) {
        self.state = match self.state {
            State::PendingReview { approvals } if approvals + 1 >= 2 => State::Published,
            State::PendingReview { approvals } => State::PendingReview {
                approvals: approvals + 1,
            },
            other => other,
        };
    }

    pub fn reject(&mut self) {
        if let State::PendingReview { .. } = self.state {
            self.state = State::Draft;
        }
    }
}
```

- `State`가 `Copy`라서 `match self.state`가 값을 이동하지 않고, `other => other`로 그대로 돌려줄 수 있다.
- listing-17-11의 main은 `approve`를 한 번만 부르므로, 과제 02 요구사항을 넣었다면 main에 `post.approve();`를 한 줄 더 넣어야 통과한다. 기본 흐름만 확인하려면 `approvals + 1 >= 2`를 `>= 1`로 바꾼다.

## 트레이트 객체 버전과 비교

| 관점 | 트레이트 객체(상태 패턴) | 열거형 |
|---|---|---|
| 상태 추가 | 구조체 + `impl State` 추가. 기존 `Post` 코드는 그대로 | 배리언트 추가 + 모든 `match`/`if` 수정. 빠뜨리면 `match`는 컴파일러가 알려주지만 `if ==` 검사는 알려주지 않음 |
| 동작 추가(예: reject) | 트레이트 메서드 추가 → **모든** 상태 구조체에 구현 필요 | `Post`에 메서드 하나 추가 |
| 한 상태의 동작 파악 | 그 상태 구조체의 `impl`만 보면 됨 | 메서드마다 흩어진 `match` 갈래를 모아 봐야 함 |
| 비용 | `Box` 힙 할당, 동적 디스패치, `Option::take` 트릭 | 할당 없음, 상태 값 복사 |
| 상태별 데이터 | 구조체 필드로 자연스러움 | 배리언트 필드로 가능 (`approvals`) |

정리: 상태가 자주 늘어나면 트레이트 객체, 동작(메서드)이 자주 늘어나면 열거형이 수정 범위가 작다.
