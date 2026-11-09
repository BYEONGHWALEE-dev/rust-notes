// OSTEP 14.4 Common Errors 일곱 가지를 Rust로 옮기면 각각 어떻게 되는가.
// 짝이 되는 C 코드: ../c/mem_bugs.c
// 주석 처리한 줄의 주석을 풀면 해당 에러 코드로 컴파일이 실패한다(직접 확인해 볼 것).
// 실행: cargo run

fn main() {
    let src = "hello";

    // 1. Forgetting To Allocate Memory
    //    C: char *dst; strcpy(dst, src);  -> 할당 안 된 곳에 쓰기
    //    Rust: 할당과 복사가 한 번에 일어나서 "할당 안 된 dst"를 만들 방법이 없다.
    let dst = String::from(src);
    // let dst2: String; println!("{dst2}"); // E0381 used binding `dst2` isn't initialized
    println!("1) dst = {dst}");

    // 2. Not Allocating Enough Memory (buffer overflow)
    //    C: malloc(strlen(src)) 로 1바이트 모자란 버퍼
    //    Rust: String은 길이·용량을 스스로 관리하고 모자라면 재할당한다.
    let mut buf = String::with_capacity(2);
    buf.push_str(src);
    println!(
        "2) len = {}, capacity >= len: {}",
        buf.len(),
        buf.capacity() >= buf.len()
    );
    //    고정 크기 배열 범위 밖 접근은 덮어쓰기 대신 None(get) 또는 panic(인덱싱)이 된다.
    let arr = [0u8; 4];
    let idx = src.len();
    match arr.get(idx) {
        Some(v) => println!("2') arr[{idx}] = {v}"),
        None => println!("2') arr.get({idx}) = None (범위 밖, 메모리는 건드리지 않음)"),
    }

    // 3. Forgetting to Initialize Allocated Memory
    //    C: malloc 결과를 초기화 없이 읽기
    //    Rust: vec![초기값; n] 처럼 초기값을 반드시 준다. with_capacity는 공간만 잡고 len = 0이다.
    let zeros = vec![0i32; 4];
    let mut sum = 0;
    for x in &zeros {
        sum += *x;
    }
    let reserved: Vec<i32> = Vec::with_capacity(4);
    println!("3) sum = {sum}, reserved.len() = {}", reserved.len());

    // 4. Forgetting To Free Memory (memory leak)
    //    반복마다 만든 String은 반복 끝에서 drop된다.
    for i in 0..3 {
        let p = format!("no leak #{i}");
        println!("4) {p}");
    }

    // 5. Freeing Memory Before You Are Done With It (dangling pointer)
    //    let r;
    //    { let s = String::from("x"); r = &s; }   // E0597 `s` does not live long enough
    //    println!("{r}");
    //    소유자보다 오래 사는 참조를 borrow checker가 거부한다.

    // 6. Freeing Memory Repeatedly (double free)
    //    let a = String::from("x");
    //    let b = a;          // move: 이제 free 책임은 b 하나뿐
    //    drop(a);            // E0382 use of moved value: `a`
    let a = String::from("owned once");
    let b = a;
    println!("6) b = {b} (a는 move되어 무효)");

    // 7. Calling free() Incorrectly (malloc이 주지 않은 주소를 free)
    //    Rust에는 임의 주소를 free하는 safe API가 없다.
    //    &data[50..] 는 빌린 슬라이스라 스코프가 끝나도 아무것도 해제하지 않는다.
    let data = vec![0i32; 100];
    let tail = &data[50..];
    println!("7) tail.len() = {} (해제 책임은 data에게만 있다)", tail.len());
}
