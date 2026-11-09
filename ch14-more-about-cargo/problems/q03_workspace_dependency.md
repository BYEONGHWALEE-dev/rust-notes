<!-- 문제 q03 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 14.3 카고 작업공간 -->
<!-- 실행: 아래 구조를 직접 만들어 최상위 `add/`에서 `cargo build` -->

# 문제 q03 — 작업공간 안의 크레이트끼리 의존하기

- 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 14.3 카고 작업공간

## 상황

```text
add/
├── Cargo.toml
├── adder/
│   ├── Cargo.toml
│   └── src/main.rs
└── add_one/
    ├── Cargo.toml
    └── src/lib.rs
```

`add/Cargo.toml`

```toml
[workspace]

members = [
    "adder",
    "add_one",
]
```

`add/adder/Cargo.toml`

```toml
[package]
name = "adder"
version = "0.1.0"
edition = "2021"

[dependencies]
```

`add/add_one/Cargo.toml`

```toml
[package]
name = "add_one"
version = "0.1.0"
edition = "2021"

[dependencies]
```

`add/add_one/src/lib.rs`

```rust
pub fn add_one(x: i32) -> i32 {
    x + 1
}
```

`add/adder/src/main.rs`

```rust
use add_one;

fn main() {
    let num = 10;
    println!("{num} plus one is {}!", add_one::add_one(num));
}
```

## 질문

1. `add/`에서 `cargo build`를 하면 어떤 크레이트에서, 어떤 에러가 나는가?
2. "같은 작업공간에 있는데 왜 못 찾는가?"에 답하라. 작업공간이 공유하는 것과 공유하지 않는 것을 구분해 설명한다.
3. 고치는 방법을 2가지 이상 제시하고 트레이드오프를 적어라.
