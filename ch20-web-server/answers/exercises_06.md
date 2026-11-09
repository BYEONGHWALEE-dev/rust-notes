# 과제 06 모범 답안 — 웹 요청 외의 작업

> 검증: 미실행 (Rust 미설치 상태에서 작성. 과제 디렉토리에서 `cargo run`으로 확인할 것)

## main.rs: 100,000 미만 소수 개수를 8조각으로 나눠 세기

```rust
use hello::ThreadPool;
use std::sync::mpsc;

fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut i = 2;
    while i * i <= n {
        if n % i == 0 {
            return false;
        }
        i += 1;
    }
    true
}

fn main() {
    const CHUNKS: u64 = 8;
    const CHUNK_SIZE: u64 = 12_500;

    let (tx, rx) = mpsc::channel();
    {
        let pool = ThreadPool::new(4);
        for chunk in 0..CHUNKS {
            let tx = tx.clone();
            pool.execute(move || {
                let start = chunk * CHUNK_SIZE;
                let end = start + CHUNK_SIZE;
                let count = (start..end).filter(|&n| is_prime(n)).count();
                tx.send((chunk, count)).unwrap();
            });
        }
    } // 풀 drop → 모든 작업 완료 대기
    drop(tx);

    let mut results: Vec<(u64, usize)> = rx.iter().collect();
    results.sort();

    for (chunk, count) in &results {
        println!("chunk {chunk}: {count}");
    }
    let total: usize = results.iter().map(|(_, c)| c).sum();
    println!("primes below {}: {total}", CHUNKS * CHUNK_SIZE);
}
```

마지막 줄은 `primes below 100000: 9592`다. 조각별 줄은 `chunk` 번호로 정렬했으므로 실행마다 같은 순서로 나온다. 단, 최종 lib.rs의 워커가 찍는 `Worker N got a job; executing.` 줄은 순서가 매번 다르게 섞여 나온다(원하면 lib.rs의 `println!`을 지운다).

## 포인트

- 결과는 `(조각 번호, 개수)`로 보내서 받은 뒤 정렬한다. 완료 순서는 비결정적이다.
- 원본 `tx`를 `drop`하지 않으면 `rx.iter()`가 끝나지 않는다.
- 풀을 블록 안에 넣어 블록 끝에서 drop되게 했다. `Drop`의 join 덕분에 블록을 나오면 모든 작업이 끝나 있다.
- 비교해 볼 것: `ThreadPool::new(1)`과 `new(4)`의 실행 시간 차이(`std::time::Instant`로 측정).
