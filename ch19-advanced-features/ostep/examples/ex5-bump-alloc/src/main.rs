// ex5-bump-alloc — 로드맵 2단계 "직접 만들기": raw pointer 로 만든 bump allocator
// 실행: cargo run
//
// OSTEP 연결: 17장 free-space management 의 가장 단순한 극단(해제 없이 앞으로만 자른다),
// 18·20장에서 OS 가 page table 용 frame 을 "다음 빈 페이지"로 집어 오는 모습.
// xv6 연결: 부팅 초기에 kalloc 이 준비되기 전 쓰는 early allocator 가 이런 꼴이다.
//
// Rust 19장 연결(19.1 안전하지 않은 러스트): unsafe 는 alloc 과 drop 두 곳에만 가두고,
// 바깥에는 안전한 인터페이스(&mut T 를 돌려주는 alloc)만 내놓는다. split_at_mut 와 같은 구조다.

use std::cell::Cell;
use std::mem::{align_of, size_of};
use std::ptr;

pub struct Arena {
    start: *mut u8,
    words: usize, // backing 버퍼 길이(u64 단위). Drop 에서 Box 를 되살릴 때 필요하다.
    size: usize,  // 바이트 단위 용량
    next: Cell<usize>,
}

impl Arena {
    pub fn new(size: usize) -> Arena {
        // u64 배열로 잡아서 시작 주소가 8바이트 정렬임을 보장한다(offset 출력을 결정적으로 만들기 위해).
        let words = (size + 7) / 8;
        let buf: Box<[u64]> = vec![0u64; words].into_boxed_slice();
        let start = Box::into_raw(buf) as *mut u64 as *mut u8;
        Arena {
            start,
            words,
            size,
            next: Cell::new(0),
        }
    }

    /// 값을 arena 에 복사하고 그 자리를 가리키는 &mut T 를 돌려준다. 공간이 모자라면 None.
    ///
    /// T: Copy 로 제한하는 이유: arena 는 개별 값의 drop 을 부르지 않는다. Drop 이 있는 타입
    /// (String, Vec 등)을 넣으면 그 안의 heap 메모리가 새기 때문이다.
    pub fn alloc<T: Copy>(&self, value: T) -> Option<&mut T> {
        let align = align_of::<T>();
        let used = self.next.get();
        let addr = self.start as usize + used;
        let pad = (align - addr % align) % align;
        let offset = used + pad;
        let end = offset.checked_add(size_of::<T>())?;
        if end > self.size {
            return None;
        }
        self.next.set(end);

        // SAFETY:
        // - offset..end 는 [0, size) 안이므로 start.add(offset) 은 같은 할당 안을 가리킨다.
        // - pad 로 align_of::<T>() 정렬을 맞췄다.
        // - next 를 end 로 옮겼으므로 이 구간은 다시는 다른 alloc 에 나가지 않는다 -> &mut 가 겹치지 않는다.
        // - 돌려주는 &mut T 의 수명은 &self 에 묶여서 Arena 가 drop 되기 전까지만 쓸 수 있다.
        unsafe {
            let p = self.start.add(offset) as *mut T;
            p.write(value);
            Some(&mut *p)
        }
    }

    pub fn used(&self) -> usize {
        self.next.get()
    }

    /// r 이 arena 시작에서 몇 바이트 떨어져 있나. 출력용.
    pub fn offset_of<T>(&self, r: &T) -> usize {
        r as *const T as usize - self.start as usize
    }
}

impl Drop for Arena {
    fn drop(&mut self) {
        // SAFETY: start 와 words 는 new 에서 Box::into_raw 로 만든 그 값이고, 여기서 한 번만 되살린다.
        unsafe {
            let slice = ptr::slice_from_raw_parts_mut(self.start as *mut u64, self.words);
            drop(Box::from_raw(slice));
        }
    }
}

fn main() {
    let arena = Arena::new(32);

    let a = arena.alloc(7u8).expect("u8");
    let b = arena.alloc(0xABCDu16).expect("u16");
    let c = arena.alloc(42u64).expect("u64");
    let d = arena.alloc([1u32; 4]).expect("[u32; 4]");

    println!("u8       at offset {:2}, value {}", arena.offset_of(a), a);
    println!("u16      at offset {:2}, value {:#x}", arena.offset_of(b), b);
    println!("u64      at offset {:2}, value {}", arena.offset_of(c), c);
    println!("[u32; 4] at offset {:2}, value {:?}", arena.offset_of(d), d);
    println!("used = {} / 32 bytes", arena.used());

    // 받은 &mut 로 각자 고쳐도 서로 겹치지 않는다.
    *c += 1;
    d[3] = 9;
    println!("after write: c = {}, d = {:?}", c, d);

    match arena.alloc(1u8) {
        Some(_) => println!("unexpected: arena should be full"),
        None => println!("arena full: alloc(1u8) -> None"),
    }

    // 실제 주소도 볼 수 있다. 값은 실행마다 다르다(ASLR).
    println!("arena start ~ {:p}, c at {:p}", a, c);
}
