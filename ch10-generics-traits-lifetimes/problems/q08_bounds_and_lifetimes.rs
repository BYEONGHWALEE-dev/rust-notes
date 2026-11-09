// 문제 q08 — 유형: 출력 예측 | 난이도: ★★★ | 관련 절: 10.2 (트레이트 바운드를 사용해 조건부로 메서드 구현하기), 10.3 (제네릭 타입 매개변수, 트레이트 바운드, 라이프타임을 한 곳에 사용해 보기)
// 질문: 이 코드는 컴파일된다. 실행하면 무엇이 출력될까?
use std::fmt::Display;

struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("큰 쪽 x = {}", self.x);
        } else {
            println!("큰 쪽 y = {}", self.y);
        }
    }
}

fn longest_with_note<'a, T: Display>(x: &'a str, y: &'a str, note: T) -> &'a str {
    println!("공지: {}", note);
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    Pair::new(3, 3).cmp_display();
    Pair::new("apple", "banana").cmp_display();
    Pair::new(2.5, -1.0).cmp_display();

    let r = longest_with_note("가나", "abcd", 42);
    println!("{}", r);
}
