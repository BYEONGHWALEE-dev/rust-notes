# 과제 01 모범 답안 — ThreadPool::build

> 검증: 미실행 (Rust 미설치 상태에서 작성. 과제 디렉토리에서 `cargo run`으로 확인할 것)

## lib.rs (listing-20-13 단계 기준)

```rust
use std::fmt;

pub struct ThreadPool;

#[derive(Debug, PartialEq)]
pub enum PoolCreationError {
    ZeroSize,
}

impl fmt::Display for PoolCreationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PoolCreationError::ZeroSize => write!(f, "thread pool size must be greater than zero"),
        }
    }
}

impl std::error::Error for PoolCreationError {}

impl ThreadPool {
    /// Create a new ThreadPool.
    ///
    /// # Errors
    ///
    /// Returns `PoolCreationError::ZeroSize` if `size` is zero.
    pub fn build(size: usize) -> Result<ThreadPool, PoolCreationError> {
        if size == 0 {
            return Err(PoolCreationError::ZeroSize);
        }
        Ok(ThreadPool)
    }

    pub fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
    }
}
```

최종 코드(no-listing-07)에 적용할 때는 `assert!(size > 0);` 자리를 위의 `if`로 바꾸고, 마지막 `ThreadPool { workers, sender: Some(sender) }`를 `Ok(...)`로 감싸면 된다.

## main.rs 변경

```rust
use std::process;

let pool = ThreadPool::build(4).unwrap_or_else(|err| {
    eprintln!("Problem creating thread pool: {err}");
    process::exit(1);
});
```

## new vs build 비교

| 관점 | `new` + `assert!` | `build` + `Result` |
|---|---|---|
| 0을 넘기는 원인 | 거의 항상 프로그래머 실수(상수 4를 하드코딩) | 설정 파일·명령줄 인수처럼 외부 입력 |
| 호출 쪽 코드 | 간단 | `?`나 `unwrap_or_else` 필요 |
| 문서 | `# Panics` 절 | `# Errors` 절 |
| 이름 관례 | `new`는 실패하지 않는다고 기대됨 | `build`/`try_new`는 실패 가능 |

책의 서버처럼 크기가 코드에 고정되어 있으면 `new`가, 크기를 사용자가 정하면 `build`가 맞다(9.3 "panic!을 쓸 것인가 말 것인가").
