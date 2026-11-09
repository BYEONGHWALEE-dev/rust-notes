# 과제 03 모범 답안 — 문서 추가

> 검증: 미실행 (Rust 미설치 상태에서 작성. `cargo doc --open`, `cargo test --doc`으로 확인할 것)

## lib.rs에 추가할 문서 주석 예시

```rust
//! # hello
//!
//! 고정된 개수의 스레드로 작업을 실행하는 간단한 스레드 풀.
//! 20장 웹 서버에서 연결마다 스레드를 만드는 대신 이 풀에 작업을 맡긴다.

/// 미리 만들어 둔 워커 스레드들에게 작업을 나눠 주는 스레드 풀.
///
/// 풀이 drop되면 새 작업을 더 받지 않고, 이미 큐에 들어간 작업을
/// 모두 실행한 뒤 모든 워커 스레드를 join한다.
pub struct ThreadPool { /* ... */ }

impl ThreadPool {
    /// 워커 스레드 `size`개를 가진 풀을 만든다.
    ///
    /// # Panics
    ///
    /// `size`가 0이면 panic한다.
    pub fn new(size: usize) -> ThreadPool { /* ... */ }

    /// 클로저 `f`를 큐에 넣는다. 놀고 있는 워커 하나가 꺼내 실행한다.
    ///
    /// 바로 반환하며, 작업이 언제 어느 워커에서 실행될지는 정해져 있지 않다.
    /// 작업은 다른 스레드로 옮겨지므로 `Send + 'static`이어야 한다.
    ///
    /// # Examples
    ///
    /// ```
    /// use hello::ThreadPool;
    /// use std::sync::mpsc;
    ///
    /// let (tx, rx) = mpsc::channel();
    /// {
    ///     let pool = ThreadPool::new(2);
    ///     pool.execute(move || tx.send(42).unwrap());
    /// } // 여기서 풀이 drop되며 작업이 끝날 때까지 기다린다
    /// assert_eq!(rx.recv().unwrap(), 42);
    /// ```
    ///
    /// # Panics
    ///
    /// 내부 채널이 닫혀 있으면 panic한다(정상 사용에서는 일어나지 않는다).
    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    { /* ... */ }
}
```

## 포인트

- `# Panics`, `# Errors`, `# Examples`는 14.2에서 본 관례적인 절 이름이다.
- 문서 예제는 `cargo test`가 실제로 컴파일·실행한다(문서 테스트). 그래서 예제는 네트워크 없이 끝나는 코드여야 한다. 위 예제는 채널로 결과를 확인한다.
- `Drop`의 동작(종료 시 대기)은 `impl Drop` 위보다 구조체 문서에 적는 편이 `cargo doc`에서 잘 보인다.
- 최종 코드의 워커는 `Worker 0 got a job; executing.` 같은 줄을 출력하므로 문서 테스트 실행 시 이 출력이 섞일 수 있다(테스트 성공에는 영향 없음).
