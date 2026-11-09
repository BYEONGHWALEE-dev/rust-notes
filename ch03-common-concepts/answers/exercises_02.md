# 과제 02 모범 답안 — n번째 피보나치 수

> 검증: 미실행 (Rust 미설치 상태에서 작성. `exercises/02_fibonacci`에서 `cargo run`으로 확인할 것)

## 답안 (반복)

```rust
fn fibonacci(n: u32) -> u64 {
    if n == 0 {
        return 0;
    }

    let mut prev: u64 = 0; // F(i-1)
    let mut curr: u64 = 1; // F(i)

    for _ in 1..n {
        let next = prev + curr;
        prev = curr;
        curr = next;
    }

    curr
}

fn main() {
    for n in 0..=20 {
        println!("F({n}) = {}", fibonacci(n));
    }
    println!("F(93) = {}", fibonacci(93));
}
```

예상 출력 일부: `F(10) = 55`, `F(20) = 6765`, `F(93) = 12200160415121876738`.

## 포인트

- `for _ in 1..n`: 반복 횟수만 필요하고 값은 쓰지 않으므로 `_`로 받는다. `1..n`은 끝을 포함하지 않는다.
- `0..=20`은 끝을 포함하는 범위다(책 3장에는 `..`만 나오지만 같은 문법 계열이다).
- **오버플로**: `F(93)`까지는 `u64`에 들어가지만 `F(94) = 19740274219868223167`은 `u64::MAX`(18446744073709551615)보다 크다. 디버그 빌드(`cargo run`)에서는 panic(`attempt to add with overflow`), 릴리스 빌드(`cargo run --release`)에서는 2의 보수 래핑으로 틀린 값이 나온다(3.2 '정수 오버플로우').
- 흔한 실수: `prev, curr`를 `F(i), F(i+1)`로 두고 `n`번 반복하면 `F(93)`을 구하는 마지막 반복에서 쓰지도 않을 `F(94)`를 계산하다 panic한다. 위 답안은 `curr`가 `F(n)`에 도달하면 멈추므로 `n = 93`까지 안전하다.

## 재귀 버전 (비교용)

```rust
fn fibonacci_rec(n: u32) -> u64 {
    if n < 2 {
        n as u64
    } else {
        fibonacci_rec(n - 1) + fibonacci_rec(n - 2)
    }
}
```

`if`가 표현식이라 두 갈래 값이 그대로 반환된다(3.5). 호출 수가 지수적으로 늘어 `n = 40` 근처부터 체감될 만큼 느리다. `n as u64`는 타입 변환이며 책에서는 뒤에서 다룬다.
