// 문제 q05 — 유형: 구현 | 난이도: ★★★ | OSTEP 17 free list, 18.1 "OS keeps a free list of all free pages" (+ xv6 kalloc 미리 보기)
// 질문: 물리 frame 번호를 보관하는 free list 를 raw pointer 연결 리스트로 만들어라.
//   - push / pop / Drop 의 todo!() 를 채운다. unsafe 는 꼭 필요한 곳에만 쓰고, 각 unsafe 위에
//     "왜 안전한가"를 SAFETY 주석으로 적는다.
//   - 바깥 사용자는 unsafe 없이 FreeList 를 쓸 수 있어야 한다(안전한 인터페이스).
//   - xv6 의 kalloc.c 는 `struct run { struct run *next; }` 를 빈 페이지 안에 직접 써 넣는다.
//     여기서는 그 대신 Box 로 노드를 heap 에 만든다(Box::into_raw / Box::from_raw).
// 확인: rustc --edition 2021 q05_free_list_raw.rs && ./q05_free_list_raw
//       todo!() 를 채우기 전에는 컴파일은 되지만(경고 몇 개) 실행하면 첫 push 에서 panic 하고,
//       unwinding 중 Drop 의 todo!() 가 다시 panic 해서 abort 된다.

use std::ptr;

struct Node {
    frame: usize,
    next: *mut Node,
}

pub struct FreeList {
    head: *mut Node,
    len: usize,
}

impl FreeList {
    pub fn new() -> FreeList {
        FreeList {
            head: ptr::null_mut(),
            len: 0,
        }
    }

    /// frame 을 리스트 맨 앞에 넣는다(kfree 에 해당).
    pub fn push(&mut self, frame: usize) {
        todo!()
    }

    /// 맨 앞 frame 을 꺼낸다(kalloc 에 해당). 비어 있으면 None.
    pub fn pop(&mut self) -> Option<usize> {
        todo!()
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

impl Drop for FreeList {
    /// 남은 노드를 모두 해제한다. 빠뜨리면 메모리가 샌다.
    fn drop(&mut self) {
        todo!()
    }
}

fn main() {
    let mut free = FreeList::new();
    for frame in [3, 7, 5, 2] {
        free.push(frame);
    }
    println!("len = {}", free.len());
    println!("pop = {:?}", free.pop());
    println!("pop = {:?}", free.pop());
    free.push(100);
    println!("pop = {:?}", free.pop());
    println!("len = {}", free.len());
    // 남은 노드 2개는 free 가 scope 를 벗어날 때 Drop 이 해제한다.
}
