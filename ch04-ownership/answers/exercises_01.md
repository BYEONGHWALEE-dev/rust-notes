# 과제 01 모범 답안 — 예제 4-3에 `s`, `x` 사용 코드 넣기

> 검증: 미실행 (Rust 미설치 상태에서 작성. `exercises/01_ownership_and_functions`에서 `cargo build`로 확인할 것)

## 실험 코드

```rust
fn main() {
    let s = String::from("hello");
    let x = 5;

    println!("before: {s} {x}");   // (1) OK: 둘 다 아직 main 소유

    takes_ownership(s);            // s의 값이 some_string으로 이동
    makes_copy(x);                 // x는 i32(Copy)라 복사본이 넘어감

    println!("after x: {x}");      // (3) OK
    println!("after s: {s}");      // (2) 에러
}

fn takes_ownership(some_string: String) {
    println!("{}", some_string);
} // some_string drop → 힙 메모리 해제

fn makes_copy(some_integer: i32) {
    println!("{}", some_integer);
}
```

## 결과

| 위치 | 결과 | 이유 |
|---|---|---|
| (1) `takes_ownership(s)` 전 `s` 사용 | OK | 아직 이동 전 |
| (2) `takes_ownership(s)` 후 `s` 사용 | 컴파일 에러 E0382 `borrow of moved value: `s`` | `String`은 `Copy`가 아니라 함수 인자로 넘길 때 이동한다 |
| (3) `makes_copy(x)` 후 `x` 사용 | OK | `i32`는 `Copy`라 복사만 일어난다 |

예상 에러 핵심:

```text
error[E0382]: borrow of moved value: `s`
  |     let s = String::from("hello");
  |         - move occurs because `s` has type `String`, which does not implement the `Copy` trait
  |     takes_ownership(s);
  |                     - value moved here
  |     println!("after s: {s}");
  |                        ^^^ value borrowed here after move
```

컴파일러는 보통 `takes_ownership`의 매개변수를 참조자로 바꾸거나 `s.clone()`을 넘기라는 help도 함께 낸다.

## 더 해 보기 답

- `takes_ownership(s.clone())`: 힙 데이터까지 복사한 새 `String`이 넘어가므로 `s`는 계속 유효하다. 대가는 할당과 복사 비용.
- 소유권을 되돌려받기(예제 4-4 방식):

  ```rust
  fn takes_and_gives_back(some_string: String) -> String {
      println!("{}", some_string);
      some_string
  }
  // main: let s = takes_and_gives_back(s);
  ```

  동작하지만 번거롭다. 4.2에서 배우는 참조자(`&String` 또는 `&str`)로 빌려주는 방식이 정석이다.
