// 문제 q04 — 유형: 구현 | 난이도: ★★☆ | OSTEP 4.3 Process Creation, 그림 4.1
// 질문: q03의 주소 공간을 struct로 표현했다. todo!()를 채워 main의 assert가 모두 통과하게 하라.
//   - Region::last(): 구역의 마지막 바이트 주소 (start + size - 1)
//   - Region::contains(addr): addr이 [start, start + size) 안에 있는가
//   - AddressSpace::region_of(addr): "code" / "data" / "heap" / "stack" / "unmapped"
//   - AddressSpace::gap(): heap 끝과 stack 시작 사이 바이트 수
//   - AddressSpace::grow_heap(&mut self, bytes): heap을 늘리되, stack과 겹치면 늘리지 않고 false 반환
// 확인: rustc --edition 2021 q04_aspace.rs && ./q04_aspace   → "ok"
const KB: usize = 0x400;

struct Region {
    start: usize,
    size: usize,
}

impl Region {
    fn last(&self) -> usize {
        todo!()
    }

    fn contains(&self, addr: usize) -> bool {
        todo!()
    }
}

struct AddressSpace {
    code: Region,
    data: Region,
    heap: Region,
    stack: Region,
}

impl AddressSpace {
    fn region_of(&self, addr: usize) -> &'static str {
        todo!()
    }

    fn gap(&self) -> usize {
        todo!()
    }

    fn grow_heap(&mut self, bytes: usize) -> bool {
        todo!()
    }
}

fn main() {
    let mut a = AddressSpace {
        code: Region { start: 0, size: 3 * KB },
        data: Region { start: 3 * KB, size: KB },
        heap: Region { start: 4 * KB, size: 2 * KB },
        stack: Region { start: 12 * KB, size: 4 * KB },
    };
    assert_eq!(a.code.last(), 0x0BFF);
    assert_eq!(a.stack.last(), 0x3FFF);
    assert_eq!(a.region_of(0x0A00), "code");
    assert_eq!(a.region_of(0x0E10), "data");
    assert_eq!(a.region_of(0x2000), "unmapped");
    assert_eq!(a.region_of(0x3FF0), "stack");
    assert_eq!(a.gap(), 6 * KB);
    assert!(a.grow_heap(5 * KB));
    assert_eq!(a.heap.last(), 0x2BFF);
    assert!(!a.grow_heap(2 * KB)); // 0x2C00 + 2KB = 0x3400 > 0x3000: stack과 충돌
    assert_eq!(a.heap.size, 7 * KB); // 실패한 grow는 아무것도 바꾸지 않는다
    println!("ok");
}
