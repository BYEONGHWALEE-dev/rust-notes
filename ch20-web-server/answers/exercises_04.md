# 과제 04 모범 답안 — 테스트 추가

> 검증: 미실행 (Rust 미설치 상태에서 작성. 과제 디렉토리에서 `cargo test`로 확인할 것)

## lib.rs 끝에 추가

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    #[should_panic]
    fn new_panics_on_zero_size() {
        ThreadPool::new(0);
    }

    #[test]
    fn runs_every_job_exactly_once() {
        let (tx, rx) = mpsc::channel();
        {
            let pool = ThreadPool::new(3);
            for i in 0..10 {
                let tx = tx.clone();
                pool.execute(move || tx.send(i).unwrap());
            }
        } // drop: 모든 작업 완료 + 워커 join
        drop(tx);

        let mut got: Vec<i32> = rx.iter().collect();
        got.sort();
        assert_eq!(got, (0..10).collect::<Vec<i32>>());
    }

    #[test]
    fn drop_waits_for_running_job() {
        let done = Arc::new(AtomicBool::new(false));
        {
            let pool = ThreadPool::new(1);
            let done = Arc::clone(&done);
            pool.execute(move || {
                thread::sleep(Duration::from_millis(100));
                done.store(true, Ordering::SeqCst);
            });
        }
        assert!(done.load(Ordering::SeqCst));
    }
}
```

## 포인트

- `use super::*;`로 `ThreadPool`뿐 아니라 lib.rs가 이미 가져온 `Arc`, `thread`도 쓸 수 있다.
- 실행 순서는 비결정적이므로 결과를 정렬해서 비교한다. 순서에 의존하는 테스트는 가끔 실패하는 테스트(flaky test)가 된다.
- `drop_waits_for_running_job`: `Drop`이 join하지 않는다면 블록을 나오는 즉시 `done`이 아직 `false`라서 실패한다. `Drop` 구현의 핵심 보장을 검사한다. `AtomicBool` 대신 `Mutex<bool>`을 써도 된다.
- 테스트는 기본적으로 병렬로 실행되고 워커가 `println!`을 하므로 출력이 섞일 수 있다. 출력은 성공한 테스트에서는 캡처되어 보이지 않는다(11.2).
