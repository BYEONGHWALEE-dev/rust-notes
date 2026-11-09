# 과제 05 모범 답안 — 타입 상태 버전에 요구사항 적용

> 검증: 미실행 (Rust 미설치 상태에서 작성. 과제 디렉토리에서 `cargo run`으로 확인할 것)

## lib.rs (listing-17-21 확장)

```rust
pub struct Post {
    content: String,
}

pub struct DraftPost {
    content: String,
}

impl Post {
    pub fn new() -> DraftPost {
        DraftPost {
            content: String::new(),
        }
    }

    pub fn content(&self) -> &str {
        &self.content
    }
}

impl DraftPost {
    pub fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }

    pub fn request_review(self) -> PendingReviewPost {
        PendingReviewPost {
            content: self.content,
        }
    }
}

pub struct PendingReviewPost {
    content: String,
}

impl PendingReviewPost {
    // 승인 한 번 → 아직 Post가 아니다
    pub fn approve(self) -> ApprovedOncePost {
        ApprovedOncePost {
            content: self.content,
        }
    }

    pub fn reject(self) -> DraftPost {
        DraftPost {
            content: self.content,
        }
    }
}

pub struct ApprovedOncePost {
    content: String,
}

impl ApprovedOncePost {
    pub fn approve(self) -> Post {
        Post {
            content: self.content,
        }
    }

    pub fn reject(self) -> DraftPost {
        DraftPost {
            content: self.content,
        }
    }
}
```

## main.rs

```rust
use blog::Post;

fn main() {
    let mut post = Post::new();
    post.add_text("I ate a salad for lunch today");

    let post = post.request_review();
    let mut post = post.reject();          // 다시 초안 → 수정 가능
    post.add_text("!");

    let post = post.request_review();
    let post = post.approve();             // ApprovedOncePost
    // post.content();                     // 컴파일 에러: ApprovedOncePost에는 content가 없다 (E0599)
    let post = post.approve();             // Post
    assert_eq!("I ate a salad for lunch today!", post.content());
}
```

## 생각해 볼 점

- "Draft에서만 텍스트 추가"는 이미 만족한다. `add_text`가 `DraftPost`에만 있으므로 다른 상태에서 부르면 E0599(no method named `add_text`)가 난다. 상태 패턴 버전은 런타임에 무시했지만, 이 버전은 컴파일 타임에 거부한다.
- "approve 두 번"을 런타임 카운터(`approvals: u32`)로 하면 반환 타입이 `Post`일 수도 `PendingReviewPost`일 수도 있어 타입 하나로 표현하기 어렵다(`Result<Post, PendingReviewPost>` 등으로 감싸야 함). 횟수가 고정된 2라서 상태 타입을 하나 더 만드는 쪽이 자연스럽다. 횟수가 설정값이면 런타임 표현이 낫다.
- 단점: 호출하는 쪽이 `let post = ...`로 매번 재바인딩해야 하고, 상태 전이 지식이 각 타입의 메서드에 흩어진다(책이 말한 "객체 지향 상태 패턴을 잘 따르지 않음").
