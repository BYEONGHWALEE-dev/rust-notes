// 문제 q04 — 유형: 구현 | 난이도: ★★☆ | OSTEP 26.4 The Wish For Atomicity / 28.11 Fetch-And-Add
// 질문: (1) 두 군데 todo!()를 채워 4개 스레드가 10,000번씩 증가한 결과를 정확히 내게 하라.
//           (AtomicUsize는 책 16.3에서 이름만 나온다. 쓸 메서드: fetch_add, load)
//       (2) 채운 뒤 출력은? (join 뒤에 읽으므로 출력이 하나로 확정된다)
//       (3) 첫 번째 todo!()를 아래처럼 채우면 컴파일은 된다. 결과가 틀릴 수 있는 이유는?
//               let v = counter.load(Ordering::SeqCst);
//               counter.store(v + 1, Ordering::SeqCst);
// 확인: rustc --edition 2021 q04_atomic_impl.rs  (채우기 전에는 실행하면 "not yet implemented"로 panic)
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

fn count_with_atomic(threads: usize, loops: usize) -> usize {
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();
    for _ in 0..threads {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..loops {
                // TODO: counter를 원자적으로 1 증가
                todo!()
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    // TODO: 최종 값을 읽어 반환
    todo!()
}

fn main() {
    let _ = Ordering::SeqCst; // 채우기 전 unused import 경고를 막기 위한 줄. 채운 뒤 지워도 된다
    println!("result = {}", count_with_atomic(4, 10_000));
}
