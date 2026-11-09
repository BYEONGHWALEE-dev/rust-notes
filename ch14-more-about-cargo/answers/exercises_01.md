# 과제 01 모범 답안 — `add_two` 크레이트 추가하기

> 검증: 미실행 (Rust 미설치 상태에서 작성. `cd exercises/01_add_two_crate/add && cargo run -p adder && cargo test`로 확인할 것)

## 만드는 명령

```sh
cd exercises/01_add_two_crate/add
cargo new add_two --lib
```

책(Rust 1.67 시절 cargo) 기준으로는 `members`에 자동으로 추가되지 않으므로 직접 넣는다. 최근 cargo는 작업공간 안에서 `cargo new`를 하면 `members`에 자동으로 추가하기도 하니, 넣기 전에 파일을 먼저 확인한다.

## 바뀐 파일

`add/Cargo.toml`

```toml
[workspace]

members = [
    "adder",
    "add_one",
    "add_two",
]
```

`add/add_two/src/lib.rs`

```rust
pub fn add_two(x: i32) -> i32 {
    x + 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(4, add_two(2));
    }
}
```

`add/adder/Cargo.toml`의 `[dependencies]`

```toml
add_one = { path = "../add_one" }
add_two = { path = "../add_two" }
```

`add/adder/src/main.rs`

```rust
use add_one;
use add_two;

fn main() {
    let num = 10;
    println!("Hello, world! {num} plus one is {}!", add_one::add_one(num));
    println!("Hello, world! {num} plus two is {}!", add_two::add_two(num));
}
```

## 예상 결과

- `cargo run -p adder`
  ```text
  Hello, world! 10 plus one is 11!
  Hello, world! 10 plus two is 12!
  ```
- `cargo test`: `add_one`, `add_two` 각각 `it_works` 1개 통과, `adder`는 테스트 0개. `cargo test -p add_two`는 `add_two`만 돈다.
- 빌드 결과물은 크레이트별이 아니라 최상위 `add/target/` 하나에 모인다. `Cargo.lock`도 `add/`에 하나뿐이다.

## 해설

- 작업공간은 `Cargo.lock`과 `target/`을 공유하는 패키지 묶음이다. 같은 작업공간에 있어도 의존 관계는 자동으로 생기지 않는다. `adder`가 `add_two`를 쓰려면 `[dependencies]`에 경로 의존성을 적어야 한다. 빠뜨리면 `use add_two;`에서 `error[E0432]: unresolved import `add_two``가 난다.
- 작업공간 디렉터리 안에 있는 경로 의존성은 cargo가 member로 취급하기도 하지만, 그렇게 기대지 말고 `members`에 명시한다. 그래야 `cargo test`를 최상위에서 돌릴 때 어떤 크레이트가 포함되는지 파일만 보고 알 수 있다.
- `use add_two;`는 2018 edition 이후로는 없어도 된다(`add_two::add_two(...)` 경로로 바로 접근 가능). 책 예제 형식을 따라 남겼다.
