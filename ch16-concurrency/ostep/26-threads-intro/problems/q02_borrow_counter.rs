// 문제 q02 — 유형: 고쳐 보세요 | 난이도: ★★☆ | OSTEP 26.2 Shared Data ↔ Rust 16.1, 16.3
// 질문: (1) 아래 코드는 컴파일될까? 안 된다면 주 에러 코드와 이유는?
//       (2) `thread::spawn(move || ...)`로 바꾸면 컴파일된다. 그때 출력은? 왜?
//       (3) 의도(두 스레드가 같은 counter를 1000씩 증가 → 2000 출력)대로 고쳐라.
//           Arc<Mutex<_>> 풀이와, 공유 없이 join 반환값으로 푸는 풀이 두 가지를 써 보라.
// 확인: rustc --edition 2021 q02_borrow_counter.rs
use std::thread;

fn main() {
    let mut counter = 0;
    let h1 = thread::spawn(|| {
        for _ in 0..1000 {
            counter += 1;
        }
    });
    let h2 = thread::spawn(|| {
        for _ in 0..1000 {
            counter += 1;
        }
    });
    h1.join().unwrap();
    h2.join().unwrap();
    println!("counter = {}", counter);
}
