// 문제 q02 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 10.2 트레이트로 공통된 동작 정의하기 (기본 구현, 매개변수로서의 트레이트)
// 질문: 이 코드는 컴파일된다(경고는 있을 수 있다). 실행하면 무엇이 출력될까?
trait Summary {
    fn author(&self) -> String;

    fn summarize(&self) -> String {
        format!("({}의 글 더 보기...)", self.author())
    }
}

struct Tweet {
    user: String,
    text: String,
}

struct Article {
    title: String,
    writer: String,
}

impl Summary for Tweet {
    fn author(&self) -> String {
        format!("@{}", self.user)
    }
}

impl Summary for Article {
    fn author(&self) -> String {
        self.writer.clone()
    }

    fn summarize(&self) -> String {
        format!("{} - {}", self.title, self.author())
    }
}

fn notify(item: &impl Summary) {
    println!("속보! {}", item.summarize());
}

fn main() {
    let t = Tweet {
        user: String::from("rust"),
        text: String::from("1.67 출시"),
    };
    let a = Article {
        title: String::from("러스트 입문"),
        writer: String::from("Kim"),
    };
    notify(&t);
    notify(&a);
    println!("{}", t.author());
}
