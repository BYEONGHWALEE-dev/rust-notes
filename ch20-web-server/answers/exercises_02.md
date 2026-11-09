# 과제 02 모범 답안 — Worker 직접 구현

> 검증: 미실행 (Rust 미설치 상태에서 작성). 책의 예제 20-15(`examples/listing-20-15/src/lib.rs`)가 정답이다. 아래는 같은 내용과 설명이다.

## lib.rs

```rust
use std::thread;

pub struct ThreadPool {
    workers: Vec<Worker>,
}

impl ThreadPool {
    /// Create a new ThreadPool.
    ///
    /// The size is the number of threads in the pool.
    ///
    /// # Panics
    ///
    /// The `new` function will panic if the size is zero.
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0);

        let mut workers = Vec::with_capacity(size);

        for id in 0..size {
            workers.push(Worker::new(id));
        }

        ThreadPool { workers }
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
    }
}

struct Worker {
    id: usize,
    thread: thread::JoinHandle<()>,
}

impl Worker {
    fn new(id: usize) -> Worker {
        let thread = thread::spawn(|| {});

        Worker { id, thread }
    }
}
```

## 포인트

- `Worker`와 `Worker::new`는 `pub`이 아니다. 라이브러리 사용자는 `ThreadPool`만 알면 되고, 워커는 구현 세부사항이다(17.1 캡슐화). `ThreadPool`의 `workers` 필드도 비공개라 비공개 타입을 담아도 문제없다.
- `Vec::with_capacity(size)`로 미리 공간을 잡아 재할당을 피한다.
- 이 단계에서는 `execute`가 아무것도 하지 않고, `id`/`thread` 필드를 읽지 않아 dead_code 경고가 난다. 다음 단계(20-16~)에서 채널을 붙이며 해결된다.
- `thread::spawn(|| {})`의 스레드는 즉시 끝난다. 작업을 기다리게 만드는 것은 채널을 추가한 뒤다.
