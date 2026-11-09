// 문제 q08 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 15.1 Box<T>를 사용하여 힙에 있는 데이터 가리키기
// 실행: rustc --edition 2021 q08_recursive_tree.rs && ./q08_recursive_tree
// 질문: 이 코드는 컴파일되지 않는다. 에러 코드와 이유를 적고,
//       `sum`이 10을 출력하도록 고치는 방법을 2가지 이상 제시하라. 각 방법의 트레이드오프도 적어라.

#[derive(Debug)]
enum Tree {
    Leaf(i32),
    Node(Tree, Tree),
}

use crate::Tree::{Leaf, Node};

fn sum(t: &Tree) -> i32 {
    match t {
        Leaf(v) => *v,
        Node(l, r) => sum(l) + sum(r),
    }
}

fn main() {
    let t = Node(Node(Leaf(1), Leaf(2)), Node(Leaf(3), Leaf(4)));
    println!("sum = {}", sum(&t));
}
