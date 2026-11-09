# 과제 03 모범 답안 — Draft 상태에서만 텍스트 추가

> 검증: 미실행 (Rust 미설치 상태에서 작성. 과제 디렉토리에서 `cargo run`으로 확인할 것)

## 방법 1: 상태가 `&mut String`을 받아 바꾼다 (책 힌트 그대로)

```rust
impl Post {
    pub fn add_text(&mut self, text: &str) {
        if let Some(state) = &self.state {
            state.add_text(&mut self.content, text);
        }
    }
    // ...
}

trait State {
    // ...기존 메서드...
    fn add_text(&self, _content: &mut String, _text: &str) {}
}

impl State for Draft {
    // ...
    fn add_text(&self, content: &mut String, text: &str) {
        content.push_str(text);
    }
}
```

- 상태 객체는 콘텐츠(`String`)만 받아서 바꾼다. `Post` 전체(`&mut Post`)는 받지 않으므로 상태가 `Post`의 다른 필드(`state`)를 건드릴 수 없다. 힌트의 "콘텐츠 변경은 담당하지만 `Post`를 수정할 책임은 없도록"이 이 뜻이다.
- `&self.state`(불변)와 `&mut self.content`(가변)를 동시에 빌리는 것은 서로 다른 필드라서 허용된다. `self.state_ref()` 같은 메서드를 거치면 `self` 전체를 빌리게 되어 안 된다.
- 기본 구현은 아무것도 안 함이므로 PendingReview, Published는 고칠 필요가 없다.

## 방법 2: 상태가 "붙일 텍스트"를 돌려준다

```rust
impl Post {
    pub fn add_text(&mut self, text: &str) {
        let accepted = self.state.as_ref().unwrap().text_to_add(text);
        self.content.push_str(accepted);
    }
}

trait State {
    fn text_to_add<'a>(&self, _text: &'a str) -> &'a str {
        ""
    }
}

impl State for Draft {
    fn text_to_add<'a>(&self, text: &'a str) -> &'a str {
        text
    }
}
```

- `content`와 같은 라이프타임 기법이다. 상태는 아무것도 변경하지 않고 판단만 한다.

## main.rs 확인 코드

```rust
use blog::Post;

fn main() {
    let mut post = Post::new();
    post.add_text("I ate a salad");
    post.request_review();
    post.add_text(" and a steak"); // 무시됨
    post.approve();
    post.add_text("!"); // 무시됨
    assert_eq!("I ate a salad", post.content());
}
```
