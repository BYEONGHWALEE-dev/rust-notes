// 문제 q03 — 유형: 컴파일될까? | 난이도: ★★★ | 관련 절: 15.2 Deref 트레이트로 스마트 포인터를 보통의 참조자처럼 취급하기
// 실행: rustc --edition 2021 q03_deref_coercion.rs && ./q03_deref_coercion
// 질문: (A)~(D) 줄 각각이 컴파일되는지 판단하라. 안 되는 줄이 있다면 에러 코드와 이유를 적어라.

use std::ops::Deref;

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn hello(name: &str) {
    println!("Hello, {name}!");
}

fn main() {
    let m = MyBox::new(String::from("Rust"));
    hello(&m); // (A)

    let b = Box::new(MyBox::new(String::from("Box")));
    hello(&b); // (B)

    let n = MyBox::new(5);
    let x: i32 = *n + 1; // (C)

    let s: String = *m; // (D)

    println!("{x} {s}");
}
