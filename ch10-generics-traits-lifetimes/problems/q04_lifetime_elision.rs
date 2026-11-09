// 문제 q04 — 유형: 컴파일될까? | 난이도: ★★☆ | 관련 절: 10.3 라이프타임으로 참조자의 유효성 검증하기 (라이프타임 생략)
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜? 함수/메서드 세 개를 각각 따져 보라.
fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(i) => &s[..i],
        None => s,
    }
}

fn pick(a: &str, b: &str) -> &str {
    if b.is_empty() {
        a
    } else {
        a
    }
}

struct Parser {
    text: String,
}

impl Parser {
    fn head(&self, n: usize) -> &str {
        &self.text[..n]
    }
}

fn main() {
    let p = Parser { text: String::from("hello world") };
    println!("{}", first_word(&p.text));
    println!("{}", pick("x", "y"));
    println!("{}", p.head(3));
}
