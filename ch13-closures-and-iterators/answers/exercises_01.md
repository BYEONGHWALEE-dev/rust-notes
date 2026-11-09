# 과제 01 모범 답안 — 클로저 정의와 호출 사이에 `println!` 넣기

> 검증: 미실행 (Rust 미설치 상태에서 작성. `cd exercises/01_closure_println_mut_borrow && cargo build`로 확인할 것)

## 바꾼 코드

```rust
fn main() {
    let mut list = vec![1, 2, 3];
    println!("Before defining closure: {:?}", list);

    let mut borrows_mutably = || list.push(7);
    println!("Between: {:?}", list); // 추가한 줄

    borrows_mutably();
    println!("After calling closure: {:?}", list);
}
```

## 예상 에러

`error[E0502]: cannot borrow `list` as immutable because it is also borrowed as mutable`

에러가 가리키는 세 위치:

1. `|| list.push(7)` — 클로저가 `list`를 가변 대여하는 곳 (`mutable borrow occurs here`, 클로저 본문의 `list`에 `first borrow occurs due to use of `list` in closure`라는 보조 설명이 붙는다)
2. 추가한 `println!` — 불변 대여 (`immutable borrow occurs here`)
3. `borrows_mutably();` — 가변 대여가 다시 쓰이는 곳 (`mutable borrow later used here`)

## 해설

- 클로저가 `list.push(7)`을 하므로 `list`를 `&mut`로 캡처한다. 이 가변 대여는 클로저가 만들어질 때 시작해서 클로저를 마지막으로 쓰는 `borrows_mutably();`까지 이어진다.
- 그 사이에 `println!`이 `&list`를 만들면 "가변 참조가 살아 있는 동안 다른 참조 금지" 규칙(4장)을 어긴다.
- `println!`을 `borrows_mutably();` 뒤로 옮기면 클로저를 더 쓰지 않으므로 가변 대여가 그 시점에 끝나서(NLL) 다시 컴파일된다. 원래 예제 13-5가 바로 그 형태다.
- C라면 `list`를 가리키는 포인터를 콜백 context에 넣어 두고 중간에 다른 코드가 `realloc`하는 상황이 같은 꼴이다. Rust는 클로저의 캡처도 일반 대여와 똑같이 검사한다.
