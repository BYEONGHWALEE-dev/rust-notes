// 문제 q05 — 유형: 컴파일될까? | 난이도: ★★☆ | 관련 절: 17.3 상태와 동작을 타입으로 인코딩하기
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
mod blog {
    pub struct Post {
        content: String,
    }

    pub struct DraftPost {
        content: String,
    }

    pub struct PendingReviewPost {
        content: String,
    }

    impl Post {
        pub fn new() -> DraftPost {
            DraftPost { content: String::new() }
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
            PendingReviewPost { content: self.content }
        }
    }

    impl PendingReviewPost {
        pub fn approve(self) -> Post {
            Post { content: self.content }
        }
    }
}

fn main() {
    let mut post = blog::Post::new();
    post.add_text("I ate a salad");

    let pending = post.request_review();
    post.add_text(" and a steak");

    let published = pending.approve();
    println!("{}", published.content());
}
