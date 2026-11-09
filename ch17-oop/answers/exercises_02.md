# 과제 02 모범 답안 — approve 두 번 요구

> 검증: 미실행 (Rust 미설치 상태에서 작성. 과제 디렉토리에서 `cargo run`으로 확인할 것)

## 바뀌는 부분 (listing-17-18 기준, 과제 01의 reject 포함)

`PendingReview`가 승인 횟수를 기억한다:

```rust
struct PendingReview {
    approvals: u32,
}

impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        Box::new(PendingReview { approvals: 0 })
    }
    fn approve(self: Box<Self>) -> Box<dyn State> {
        self
    }
    fn reject(self: Box<Self>) -> Box<dyn State> {
        self
    }
}

impl State for PendingReview {
    fn request_review(self: Box<Self>) -> Box<dyn State> {
        self
    }

    fn approve(self: Box<Self>) -> Box<dyn State> {
        let approvals = self.approvals + 1;
        if approvals >= 2 {
            Box::new(Published {})
        } else {
            Box::new(PendingReview { approvals })
        }
    }

    fn reject(self: Box<Self>) -> Box<dyn State> {
        Box::new(Draft {})
    }
}
```

`Post`, `Published`, `State` 트레이트는 그대로다.

## main.rs 확인 코드

```rust
use blog::Post;

fn main() {
    let mut post = Post::new();
    post.add_text("I ate a salad for lunch today");
    post.request_review();

    post.approve();
    assert_eq!("", post.content()); // 한 번으로는 부족

    post.reject(); // 승인 횟수 초기화
    post.request_review();
    post.approve();
    assert_eq!("", post.content());

    post.approve();
    assert_eq!("I ate a salad for lunch today", post.content());
}
```

## 생각해 볼 점

- `Post`의 코드는 한 줄도 바뀌지 않았다. 바뀐 것은 `PendingReview`(상태 하나)와, 그 상태를 만드는 `Draft::request_review`뿐이다.
- 반대로 "상태 간 결합" 단점도 보인다. `PendingReview`를 만드는 곳(Draft)이 `PendingReview`의 필드를 알아야 한다. `PendingReview::new()` 같은 생성 함수를 두면 결합을 줄일 수 있다.
- `self.approvals`는 `Box<Self>`를 통해 바로 읽을 수 있다(`Deref`).
