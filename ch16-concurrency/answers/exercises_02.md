# 과제 02 모범 답안 — 데드락 만들고 완화하기

> 검증: 미실행 (Rust 미설치 상태에서 작성). 데드락 버전은 실행하면 멈추는 것이 정상이다(Ctrl+C로 종료).

## 1. 데드락이 나는 프로그램

```rust
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    let a = Arc::new(Mutex::new(100));
    let b = Arc::new(Mutex::new(100));

    let (a1, b1) = (Arc::clone(&a), Arc::clone(&b));
    let t1 = thread::spawn(move || {
        let mut x = a1.lock().unwrap(); // A 먼저
        thread::sleep(Duration::from_millis(50));
        let mut y = b1.lock().unwrap(); // 그다음 B
        *x -= 10;
        *y += 10;
    });

    let (a2, b2) = (Arc::clone(&a), Arc::clone(&b));
    let t2 = thread::spawn(move || {
        let mut y = b2.lock().unwrap(); // B 먼저 (반대 순서)
        thread::sleep(Duration::from_millis(50));
        let mut x = a2.lock().unwrap(); // 그다음 A
        *y -= 5;
        *x += 5;
    });

    t1.join().unwrap();
    t2.join().unwrap();
    println!("a = {}, b = {}", *a.lock().unwrap(), *b.lock().unwrap());
}
```

t1은 A를 쥐고 B를, t2는 B를 쥐고 A를 기다린다. 둘 다 영원히 기다리므로 `println!`까지 가지 못한다. 컴파일러는 이것을 막지 않는다(데드락은 data race가 아닌 로직 에러, 16.3).

## 2. 완화 전략

### 전략 A: 락 획득 순서 고정 (가장 흔한 방법)

t2도 A → B 순서로 잡는다.

```rust
let t2 = thread::spawn(move || {
    let mut x = a2.lock().unwrap();
    thread::sleep(Duration::from_millis(50));
    let mut y = b2.lock().unwrap();
    *y -= 5;
    *x += 5;
});
```

출력: `a = 95, b = 105` (두 스레드 실행 순서와 무관하게 같다).

- 장점: 비용이 없다. 단순하다.
- 단점: 모든 코드가 순서 규칙을 지켜야 한다. 컴파일러가 강제하지 않으므로 규칙(예: "주소가 작은 쪽 먼저", "id 순")을 문서로 남겨야 한다.

### 전략 B: `try_lock` 후 물러났다가 재시도

```rust
let t2 = thread::spawn(move || loop {
    let mut y = b2.lock().unwrap();
    match a2.try_lock() {
        Ok(mut x) => {
            *y -= 5;
            *x += 5;
            break;
        }
        Err(_) => {
            drop(y); // 쥔 락을 놓아 상대가 진행하게 한다
            thread::sleep(Duration::from_millis(1));
        }
    }
});
```

- 장점: 순서 규칙이 없어도 데드락에서 빠져나온다.
- 단점: 양쪽이 똑같이 물러났다 재시도하면 계속 엇갈리는 livelock이 생길 수 있다(대기 시간에 무작위성을 주는 이유). 코드가 복잡하다.

### 전략 C: 함께 바뀌는 데이터는 Mutex 하나로 묶기

```rust
let accounts = Arc::new(Mutex::new((100, 100))); // (a, b)
// 스레드: let mut g = accounts.lock().unwrap(); g.0 -= 10; g.1 += 10;
```

- 장점: 락이 하나라 데드락이 원천적으로 없다. 두 값이 항상 일관되게 바뀐다.
- 단점: 락 범위가 커져서 A만 쓰는 작업과 B만 쓰는 작업도 서로 기다린다(동시성 감소).
