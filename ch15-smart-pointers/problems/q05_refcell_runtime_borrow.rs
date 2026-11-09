// 문제 q05 — 유형: 출력 예측 | 난이도: ★★★ | 관련 절: 15.5 RefCell<T>와 내부 가변성 패턴
// 실행: rustc --edition 2021 q05_refcell_runtime_borrow.rs && ./q05_refcell_runtime_borrow; echo "exit=$?"
// 질문: (1) 컴파일되는가? (2) 실행하면 무엇이 어떤 순서로 출력되고, 프로그램은 어떻게 끝나는가?
//       (exit 상태 값까지 적어 보라.)

use std::cell::RefCell;

fn main() {
    let cell = RefCell::new(vec![1, 2, 3]);

    {
        let r1 = cell.borrow();
        let r2 = cell.borrow();
        println!("A: {} {}", r1.len(), r2.len());
    }

    cell.borrow_mut().push(4);
    println!("B: {:?}", cell.borrow());

    let first = cell.borrow();
    println!("C: {}", first[0]);

    cell.borrow_mut().push(5);
    println!("D: {:?}", cell.borrow());
}
