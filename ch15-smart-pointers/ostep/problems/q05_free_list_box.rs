// 문제 q05 — 유형: 구현 | 난이도: ★★☆ | OSTEP 17.2 Splitting and Coalescing
// 질문: Option<Box<Node>> 로 만든 주소 순서 free list 에 대해 두 함수를 채워라.
//   - insert_sorted: start 기준 오름차순을 지키며 노드를 끼워 넣는다.
//   - coalesce: 앞 chunk 의 끝(start + size)이 뒤 chunk 의 start 와 같으면 하나로 합친다.
//   리스트를 값으로 받아 새 리스트를 돌려주는 재귀 함수로 쓰면 borrow checker 와 싸울 일이 적다.
//   unsafe 는 쓰지 않는다.
// 다음 단계: ch19-advanced-features/ostep/problems/q05_free_list_raw.rs 에서 같은 리스트를 raw pointer 로 만든다.
// 확인: rustc --edition 2021 q05_free_list_box.rs && ./q05_free_list_box
//       todo!() 를 채우기 전에는 컴파일은 되지만(unused 경고) 실행하면 panic 한다.

struct Node {
    start: usize,
    size: usize,
    next: Option<Box<Node>>,
}

fn node(start: usize, size: usize) -> Box<Node> {
    Box::new(Node {
        start,
        size,
        next: None,
    })
}

fn insert_sorted(list: Option<Box<Node>>, new: Box<Node>) -> Option<Box<Node>> {
    todo!()
}

fn coalesce(list: Option<Box<Node>>) -> Option<Box<Node>> {
    todo!()
}

fn show(list: &Option<Box<Node>>) -> String {
    let mut parts = Vec::new();
    let mut cur = list;
    while let Some(n) = cur {
        parts.push(format!("[{},{}]", n.start, n.size));
        cur = &n.next;
    }
    if parts.is_empty() {
        String::from("(empty)")
    } else {
        parts.join(" -> ")
    }
}

fn main() {
    // OSTEP 17.2: 30바이트 heap 에서 가운데 10바이트를 마지막에 free 하는 상황
    let mut list = None;
    list = insert_sorted(list, node(20, 10));
    list = insert_sorted(list, node(0, 10));
    println!("before   : {}", show(&list));
    assert_eq!(show(&list), "[0,10] -> [20,10]");

    list = insert_sorted(list, node(10, 10));
    println!("inserted : {}", show(&list));
    assert_eq!(show(&list), "[0,10] -> [10,10] -> [20,10]");

    list = coalesce(list);
    println!("coalesced: {}", show(&list));
    assert_eq!(show(&list), "[0,30]");

    // 붙어 있지 않은 chunk 는 합치지 않는다
    let mut gaps = None;
    for (s, z) in [(50, 5), (0, 10), (10, 5), (40, 10), (20, 5)] {
        gaps = insert_sorted(gaps, node(s, z));
    }
    gaps = coalesce(gaps);
    println!("gaps     : {}", show(&gaps));
    assert_eq!(show(&gaps), "[0,15] -> [20,5] -> [40,15]");
    println!("all ok");
}
