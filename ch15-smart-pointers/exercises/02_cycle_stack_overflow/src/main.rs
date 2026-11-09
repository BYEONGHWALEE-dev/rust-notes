// 과제 02 — 15.6 순환 참조는 메모리 누수를 발생시킬 수 있습니다
// 출발점: 예제 15-26 그대로다.
//
// TODO 1: 먼저 그대로 `cargo run` 하고 참조 카운트 출력을 기록한다.
// TODO 2: main 끝의 `println!("a next item = {:?}", a.tail());` 주석을 해제하고 다시 실행한다.
//         출력이 어떻게 되는지, 프로그램이 어떻게 끝나는지(종료 메시지, 종료 상태)를 기록한다.
// TODO 3: 왜 그렇게 되는지 `#[derive(Debug)]`가 하는 일과 엮어서 설명해 본다.

use crate::List::{Cons, Nil};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
enum List {
    Cons(i32, RefCell<Rc<List>>),
    Nil,
}

impl List {
    fn tail(&self) -> Option<&RefCell<Rc<List>>> {
        match self {
            Cons(_, item) => Some(item),
            Nil => None,
        }
    }
}

fn main() {
    let a = Rc::new(Cons(5, RefCell::new(Rc::new(Nil))));

    println!("a initial rc count = {}", Rc::strong_count(&a));
    println!("a next item = {:?}", a.tail());

    let b = Rc::new(Cons(10, RefCell::new(Rc::clone(&a))));

    println!("a rc count after b creation = {}", Rc::strong_count(&a));
    println!("b initial rc count = {}", Rc::strong_count(&b));
    println!("b next item = {:?}", b.tail());

    if let Some(link) = a.tail() {
        *link.borrow_mut() = Rc::clone(&b);
    }

    println!("b rc count after changing a = {}", Rc::strong_count(&b));
    println!("a rc count after changing a = {}", Rc::strong_count(&a));

    // Uncomment the next line to see that we have a cycle;
    // it will overflow the stack
    // println!("a next item = {:?}", a.tail());
}
