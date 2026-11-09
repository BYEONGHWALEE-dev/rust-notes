# 과제 01 모범 답안 — 스레드 교대 실행 관찰하기

> 검증: 미실행 (Rust 미설치 상태에서 작성). 출력 순서는 OS 스케줄링에 따라 매번 달라진다.

## 관찰 포인트

1. 범위를 늘린다: 예를 들어 생성된 스레드 `1..1000`, 메인 `1..500`. 두 스레드의 줄이 섞여 나오는 구간이 늘어난다.
2. `thread::sleep`을 지우면 한 스레드가 자기 타임 슬라이스 동안 여러 줄을 몰아서 찍는 경우가 많아진다. 겹침이 줄거나, 메인 스레드가 먼저 끝나 생성된 스레드 출력이 거의 없을 수도 있다.
3. 메인 스레드가 끝나면 프로세스가 끝나므로 생성된 스레드는 중간에 끊긴다. 생성된 스레드 출력이 1~9까지 다 나오게 하려면 `JoinHandle`을 받아 `join()`한다.

## 예시 코드 (join 추가 + 범위 확대)

```rust
use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..100 {
            println!("hi number {} from the spawned thread!", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..50 {
        println!("hi number {} from the main thread!", i);
        thread::sleep(Duration::from_millis(1));
    }

    handle.join().unwrap();
}
```

- `join()` 위치를 메인 루프 **앞**으로 옮기면(책의 no-listing-01-join-too-early) 생성된 스레드가 다 끝난 뒤에 메인 루프가 시작되어 출력이 섞이지 않는다.
