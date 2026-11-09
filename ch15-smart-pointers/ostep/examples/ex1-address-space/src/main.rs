// ex1-address-space — OSTEP 13.3 The Address Space, 13.4 ASIDE "Every Address You See Is Virtual"
// 실행: cargo run   (debug 빌드 기준. release 에서는 inner 가 inline 되어 stack 비교가 달라질 수 있다)
//
// Rust 15장 연결: Box::new(x) 는 x 를 heap 에 놓고, Box 값 자체(포인터 하나)는 stack 에 있다.
// {:p} 로 찍는 값은 모두 가상 주소다. 물리 주소는 OS 와 MMU 만 안다.
// 주소는 ASLR 때문에 실행마다 다르다. 순서와 간격만 보라.

static GLOBAL: i32 = 1;

fn inner(outer: &i32) {
    let inner_local = 2;
    let outer_addr = outer as *const i32 as usize;
    let inner_addr = &inner_local as *const i32 as usize;
    println!("stack (outer)   : {:p}", outer);
    println!(
        "stack (inner)   : {:p}  ({})",
        &inner_local,
        if inner_addr < outer_addr {
            "lower: stack grows down"
        } else {
            "higher"
        }
    );
}

fn main() {
    let b1 = Box::new(10i32);
    let b2 = Box::new(20i32);
    let local = 1i32;

    println!("code  (main)    : {:p}", main as fn());
    println!("data  (static)  : {:p}", &GLOBAL);
    println!("heap  (Box 1)   : {:p}", b1); // Box 의 Pointer 구현은 heap 쪽 주소를 찍는다
    println!("heap  (Box 2)   : {:p}", b2);
    println!("stack (b1 itself): {:p}", &b1); // Box 값(포인터)이 들어 있는 stack 칸
    inner(&local);

    // Box 를 move 하면 stack 의 포인터만 복사되고 heap 데이터는 제자리에 있다.
    let heap_before = &*b1 as *const i32;
    let moved = b1;
    println!(
        "after move      : heap address unchanged = {}",
        heap_before == &*moved as *const i32
    );
}
