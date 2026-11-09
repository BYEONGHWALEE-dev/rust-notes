// 문제 q07 — 유형: C 대응 | 난이도: ★★★ | 관련 절: 15.6 순환 참조는 메모리 누수를 발생시킬 수 있습니다
// 실행: rustc --edition 2021 q07_c_cycle_leak.rs && ./q07_c_cycle_leak
// 질문: (1) 아래 C 코드에서 main이 끝날 때 해제되지 않는 노드는 무엇인가?
//       (2) Rust 코드의 출력을 순서대로 적어 보라. "drop c"는 출력되는가?
//       (3) Rust 컴파일러는 이 누수를 막아 주는가? 막지 못한다면 무엇으로 막아야 하는가?
//
// ---- 손으로 참조 카운트를 관리하는 C 코드 ----
// typedef struct Node {
//     const char *name;
//     int refcount;
//     struct Node *next;   /* 가리킬 때 refcount를 올린다 (소유) */
//     struct Node *prev;   /* refcount를 올리지 않는다 (비소유) */
// } Node;
//
// void node_release(Node *n) {
//     if (n && --n->refcount == 0) {
//         printf("drop %s\n", n->name);
//         node_release(n->next);
//         free(n);
//     }
// }
//
// /* node_new: malloc 후 name 설정, refcount = 1, next = prev = NULL */
//
// int main(void) {
//     Node *a = node_new("a");           /* refcount 1 */
//     Node *b = node_new("b");            /* refcount 1 */
//     a->next = b; b->refcount++;         /* a -> b (소유) */
//     b->prev = a;                        /* b -> a (비소유) */
//     {
//         Node *c = node_new("c");        /* refcount 1 */
//         c->next = c; c->refcount++;     /* c -> c (소유) */
//         node_release(c);
//     }
//     node_release(b);
//     node_release(a);
//     return 0;
// }
// ------------------------------------------

use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    name: &'static str,
    next: RefCell<Option<Rc<Node>>>,
    prev: RefCell<Weak<Node>>,
}

impl Node {
    fn new(name: &'static str) -> Rc<Node> {
        Rc::new(Node {
            name,
            next: RefCell::new(None),
            prev: RefCell::new(Weak::new()),
        })
    }
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

fn main() {
    let a = Node::new("a");
    let b = Node::new("b");

    *a.next.borrow_mut() = Some(Rc::clone(&b));
    *b.prev.borrow_mut() = Rc::downgrade(&a);

    println!("a strong = {}, weak = {}", Rc::strong_count(&a), Rc::weak_count(&a));
    println!("b strong = {}, weak = {}", Rc::strong_count(&b), Rc::weak_count(&b));

    {
        let c = Node::new("c");
        *c.next.borrow_mut() = Some(Rc::clone(&c));
        println!("c strong = {}", Rc::strong_count(&c));
    }

    println!("main ends");
}
