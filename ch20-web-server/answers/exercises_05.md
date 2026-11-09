# 과제 05 모범 답안 — unwrap을 견고한 에러 처리로

> 검증: 미실행 (Rust 미설치 상태에서 작성. 과제 디렉토리에서 `cargo run`으로 확인할 것)

## unwrap 목록과 실패 상황

| 위치 | 코드 | 실패하는 경우 |
|---|---|---|
| lib `execute` | `self.sender.as_ref().unwrap()` | `sender`가 이미 `take()`됨 (drop 중) — 정상 사용에선 불가능 |
| lib `execute` | `.send(job).unwrap()` | 모든 워커(=receiver 보유자)가 죽어 채널이 닫힘 |
| lib `Worker::new` | `receiver.lock().unwrap()` | 다른 워커가 락을 쥔 채 panic → Mutex poisoning |
| lib `Drop` | `thread.join().unwrap()` | 워커 스레드가 panic으로 끝남 |
| main | `TcpListener::bind(..).unwrap()` | 포트 사용 중, 권한 없음 |
| main | `stream.unwrap()` | 연결 수락 실패 |
| main `handle_connection` | `lines().next().unwrap().unwrap()` | 클라이언트가 아무것도 안 보내고 끊음, UTF-8 아님 |
| main `handle_connection` | `fs::read_to_string(..).unwrap()` | html 파일 없음 |
| main `handle_connection` | `write_all(..).unwrap()` | 클라이언트가 먼저 연결을 끊음 |

## lib.rs 주요 변경

```rust
#[derive(Debug)]
pub struct ExecuteError;

impl ThreadPool {
    pub fn execute<F>(&self, f: F) -> Result<(), ExecuteError>
    where
        F: FnOnce() + Send + 'static,
    {
        let sender = self.sender.as_ref().ok_or(ExecuteError)?;
        sender.send(Box::new(f)).map_err(|_| ExecuteError)
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());
        for worker in &mut self.workers {
            if let Some(thread) = worker.thread.take() {
                // drop은 Result를 돌려줄 수 없고, drop 안에서 panic하면 위험하므로 보고만 한다
                if thread.join().is_err() {
                    eprintln!("worker {} panicked", worker.id);
                }
            }
        }
    }
}

impl Worker {
    fn new(id: usize, receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            // 다른 워커가 panic해 락이 poison되어도 Receiver 자체는 멀쩡하므로 계속 쓴다
            let message = match receiver.lock() {
                Ok(guard) => guard.recv(),
                Err(poisoned) => poisoned.into_inner().recv(),
            };
            match message {
                Ok(job) => job(),
                Err(_) => break,
            }
        });
        Worker { id, thread: Some(thread) }
    }
}
```

## main.rs 주요 변경

```rust
use std::io;

fn main() {
    let listener = match TcpListener::bind("127.0.0.1:7878") {
        Ok(l) => l,
        Err(e) => {
            eprintln!("bind failed: {e}");
            std::process::exit(1);
        }
    };
    let pool = ThreadPool::new(4);

    for stream in listener.incoming() {
        let stream = match stream {
            Ok(s) => s,
            Err(e) => {
                eprintln!("accept failed: {e}");
                continue;
            }
        };
        let submitted = pool.execute(|| {
            if let Err(e) = handle_connection(stream) {
                eprintln!("connection error: {e}");
            }
        });
        if submitted.is_err() {
            eprintln!("thread pool is shut down");
            break;
        }
    }
}

fn handle_connection(mut stream: TcpStream) -> io::Result<()> {
    let buf_reader = BufReader::new(&mut stream);
    let request_line = match buf_reader.lines().next() {
        Some(line) => line?,
        None => return Ok(()), // 빈 연결은 조용히 끝낸다
    };
    // ... status_line, filename 결정은 그대로 ...
    let contents = fs::read_to_string(filename)?;
    let length = contents.len();
    let response = format!("{status_line}\r\nContent-Length: {length}\r\n\r\n{contents}");
    stream.write_all(response.as_bytes())?;
    Ok(())
}
```

## 포인트

- 원칙: 호출자가 대응할 수 있으면 `Result`로 올린다. 연결 하나의 실패는 로그만 남기고 다음 연결을 받는다.
- `Drop`은 `Result`를 돌려줄 수 없다. 로그로 남기거나, 필요하면 `ThreadPool::shutdown(self) -> Result<..>` 같은 명시적 종료 메서드를 따로 둔다.
- 남은 약점: 작업(`job()`) 자체가 panic하면 그 워커 스레드는 죽고 다시 만들어지지 않는다. 풀 크기가 점점 줄어든다. 워커를 다시 띄우거나 `std::panic::catch_unwind`로 막는 방법이 있지만 책 범위 밖이다.
