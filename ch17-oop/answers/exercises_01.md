# 과제 01 모범 답안 — reject 메서드

> 검증: 미실행 (Rust 미설치 상태에서 작성. 과제 디렉토리에서 `cargo run`으로 확인할 것)

## 바뀌는 부분 (listing-17-18 기준)

`Post`에 메서드 추가 (`request_review`, `approve`와 같은 모양):

```rust
impl Post {
    // ...기존 메서드...
    pub fn reject(&mut self) {
        if let Some(s) = self.state.take() {
            self.state = Some(s.reject())
        }
    }
}
```

`State` 트레이트에 메서드 추가, 각 상태가 구현:

```rust
trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
    fn approve(self: Box<Self>) -> Box<dyn State>;
    fn reject(self: Box<Self>) -> Box<dyn State>;
    fn content<'a>(&self, post: &'a Post) -> &'a str {
        ""
    }
}

impl State for Draft {
    // ...
    fn reject(self: Box<Self>) -> Box<dyn State> {
        self
    }
}

impl State for PendingReview {
    // ...
    fn reject(self: Box<Self>) -> Box<dyn State> {
        Box::new(Draft {})
    }
}

impl State for Published {
    // ...
    fn reject(self: Box<Self>) -> Box<dyn State> {
        self
    }
}
```

## main.rs 확인 코드

```rust
use blog::Post;

fn main() {
    let mut post = Post::new();
    post.add_text("I ate a salad for lunch today");

    post.request_review();
    post.reject();
    assert_eq!("", post.content());

    post.request_review();
    post.approve();
    assert_eq!("I ate a salad for lunch today", post.content());
}
```

## 생각해 볼 점

- `Post`에 바뀐 것은 위임 메서드 하나뿐이고, "어느 상태에서 reject가 의미 있는가"는 각 상태 구조체 안에 있다. 상태 패턴의 장점이다.
- 하지만 `reject`가 의미 없는 Draft/Published에도 `self`를 반환하는 구현을 써야 했다(중복). 트레이트에 `fn reject(self: Box<Self>) -> Box<dyn State> { self }` 같은 기본 구현을 두면 될 것 같지만, `Box<Self>`를 `Box<dyn State>`로 바꾸려면 `Self: Sized`가 필요해서 트레이트 기본 구현에서는 그대로 쓸 수 없다. 책이 "객체 안전성을 위반할 수 있다"고 한 부분이다.
