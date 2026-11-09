// 문제 q02 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 15.4 Rc<T>, 참조 카운트 스마트 포인터
// 실행: rustc --edition 2021 q02_rc_strong_count.rs && ./q02_rc_strong_count
// 질문: 1:부터 8:까지 각 줄에 출력되는 숫자를 적어 보라.

use std::rc::Rc;

fn take(r: Rc<String>) -> usize {
    Rc::strong_count(&r)
}

fn peek(r: &Rc<String>) -> usize {
    Rc::strong_count(r)
}

fn main() {
    let a = Rc::new(String::from("hi"));
    println!("1: {}", Rc::strong_count(&a));

    let b = Rc::clone(&a);
    println!("2: {}", Rc::strong_count(&a));

    {
        let c = a.clone();
        let v = vec![Rc::clone(&c), Rc::clone(&c)];
        println!("3: {}", Rc::strong_count(&b));
        drop(v);
        println!("4: {}", Rc::strong_count(&c));
    }

    println!("5: {}", peek(&a));
    println!("6: {}", take(Rc::clone(&a)));
    println!("7: {}", take(b));
    println!("8: {}", Rc::strong_count(&a));
}
