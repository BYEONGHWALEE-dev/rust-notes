// ex2-free-list — OSTEP 17.2 Splitting and Coalescing, 17.3 Best/Worst/First Fit
// 실행: cargo run
//
// 실제 메모리 대신 [start, size] 범위만 관리하는 할당기 시뮬레이션이다(malloc.py 에서 -H 0 과 같은 설정).
// free list 는 Option<Box<Node>> 연결 리스트이고, 주소 순서(address-ordered)로 유지해서 coalescing 을 쉽게 한다.
// 리스트 조작은 리스트를 값으로 받아 새 리스트를 돌려주는 재귀 함수로 쓴다. 소유권만 옮기므로 unsafe 가 필요 없다.
//
// 다음 단계: ch19-advanced-features/ostep/problems/q05_free_list_raw.rs 에서 같은 free list 를
// raw pointer(*mut Node)로 다시 만든다. xv6 kalloc 처럼 노드를 빈 메모리 안에 직접 써야 할 때의 준비다.

use std::collections::HashMap;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Policy {
    First,
    Best,
    Worst,
}

struct Node {
    start: usize,
    size: usize,
    next: Option<Box<Node>>,
}

struct Allocator {
    head: Option<Box<Node>>,
    // 할당된 시작 주소 -> 크기. 실제 malloc 은 이 정보를 반환 포인터 바로 앞 header 에 둔다(17.2, 그림 17.1).
    used: HashMap<usize, usize>,
    policy: Policy,
    coalesce: bool,
}

/// 주소 순서를 지키며 new 를 끼워 넣는다.
fn insert_sorted(list: Option<Box<Node>>, mut new: Box<Node>) -> Option<Box<Node>> {
    match list {
        Some(mut node) if node.start < new.start => {
            node.next = insert_sorted(node.next.take(), new);
            Some(node)
        }
        rest => {
            new.next = rest;
            Some(new)
        }
    }
}

/// start 에서 시작하는 free chunk 앞부분 size 바이트를 떼어 낸다(splitting).
/// 딱 맞으면 노드를 통째로 리스트에서 뺀다.
fn take_from(list: Option<Box<Node>>, start: usize, size: usize) -> Option<Box<Node>> {
    match list {
        Some(mut node) if node.start == start => {
            if node.size == size {
                node.next.take()
            } else {
                node.start += size;
                node.size -= size;
                Some(node)
            }
        }
        Some(mut node) => {
            node.next = take_from(node.next.take(), start, size);
            Some(node)
        }
        None => None,
    }
}

/// 이웃한(앞 chunk 끝 == 뒤 chunk 시작) chunk 를 하나로 합친다.
fn coalesce(list: Option<Box<Node>>) -> Option<Box<Node>> {
    let mut node = list?;
    node.next = coalesce(node.next.take());
    if let Some(mut next) = node.next.take() {
        if node.start + node.size == next.start {
            node.size += next.size;
            node.next = next.next.take();
        } else {
            node.next = Some(next);
        }
    }
    Some(node)
}

impl Allocator {
    fn new(base: usize, size: usize, policy: Policy, coalesce: bool) -> Allocator {
        Allocator {
            head: Some(Box::new(Node {
                start: base,
                size,
                next: None,
            })),
            used: HashMap::new(),
            policy,
            coalesce,
        }
    }

    /// 이미 조각난 free list 에서 시작하고 싶을 때 쓴다(17.3 예제).
    fn from_chunks(chunks: &[(usize, usize)], policy: Policy) -> Allocator {
        let mut a = Allocator {
            head: None,
            used: HashMap::new(),
            policy,
            coalesce: false,
        };
        for &(start, size) in chunks {
            let node = Box::new(Node {
                start,
                size,
                next: None,
            });
            a.head = insert_sorted(a.head.take(), node);
        }
        a
    }

    /// 정책에 따라 쓸 chunk 의 시작 주소를 고른다. 크기가 같으면 앞쪽 chunk 를 고른다.
    fn choose(&self, size: usize) -> Option<usize> {
        let mut chosen: Option<(usize, usize)> = None; // (start, chunk size)
        let mut cur = &self.head;
        while let Some(node) = cur {
            if node.size >= size {
                chosen = match (self.policy, chosen) {
                    (_, None) => Some((node.start, node.size)),
                    (Policy::Best, Some((_, best))) if node.size < best => {
                        Some((node.start, node.size))
                    }
                    (Policy::Worst, Some((_, worst))) if node.size > worst => {
                        Some((node.start, node.size))
                    }
                    (_, c) => c,
                };
                if self.policy == Policy::First {
                    break; // first fit 은 처음 맞는 chunk 에서 탐색을 멈춘다
                }
            }
            cur = &node.next;
        }
        chosen.map(|(start, _)| start)
    }

    fn alloc(&mut self, size: usize) -> Option<usize> {
        let start = self.choose(size)?;
        self.head = take_from(self.head.take(), start, size);
        self.used.insert(start, size);
        Some(start)
    }

    fn free(&mut self, addr: usize) -> Result<(), String> {
        let size = match self.used.remove(&addr) {
            Some(size) => size,
            None => return Err(format!("free({}): not an allocated address", addr)),
        };
        let node = Box::new(Node {
            start: addr,
            size,
            next: None,
        });
        self.head = insert_sorted(self.head.take(), node);
        if self.coalesce {
            self.head = coalesce(self.head.take());
        }
        Ok(())
    }
}

impl fmt::Display for Allocator {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.head.is_none() {
            return write!(f, "(empty)");
        }
        let mut cur = &self.head;
        let mut first = true;
        while let Some(node) = cur {
            if !first {
                write!(f, " -> ")?;
            }
            write!(f, "[{},{}]", node.start, node.size)?;
            first = false;
            cur = &node.next;
        }
        Ok(())
    }
}

fn main() -> Result<(), String> {
    println!("== 17.2 splitting: free list [0,10] -> [20,10], alloc(1)");
    let mut s = Allocator::from_chunks(&[(0, 10), (20, 10)], Policy::First);
    let got = s.alloc(1);
    println!("alloc(1) = {:?}, list = {}", got, s);

    println!("== 17.2 coalescing: 30-byte heap, first fit");
    for coalesce in [false, true] {
        let mut a = Allocator::new(0, 30, Policy::First, coalesce);
        let x = a.alloc(10).ok_or("alloc x failed")?;
        let y = a.alloc(10).ok_or("alloc y failed")?;
        let z = a.alloc(10).ok_or("alloc z failed")?;
        a.free(x)?;
        a.free(z)?;
        println!("[coalesce={}] free x, z  : {}", coalesce, a);
        println!("[coalesce={}] alloc(15)  = {:?}", coalesce, a.alloc(15));
        a.free(y)?;
        println!("[coalesce={}] free y     : {}", coalesce, a);
        println!("[coalesce={}] alloc(20)  = {:?}", coalesce, a.alloc(20));
    }

    println!("== 17.3 policies: free chunks of size 10, 30, 20, request 15");
    for policy in [Policy::Best, Policy::Worst, Policy::First] {
        let mut a = Allocator::from_chunks(&[(0, 10), (20, 30), (60, 20)], policy);
        let got = a.alloc(15);
        // 파생 Debug 는 폭 지정({:<5?})을 무시하므로 문자열로 만든 뒤 정렬한다.
        let name = format!("{:?}", policy);
        println!("{:<5} alloc(15) = {:?}, list = {}", name, got, a);
    }

    println!("== error path");
    let mut e = Allocator::new(0, 30, Policy::First, true);
    if let Err(msg) = e.free(7) {
        println!("error: {}", msg);
    }
    Ok(())
}
