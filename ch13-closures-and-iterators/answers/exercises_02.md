# 과제 02 모범 답안 — 스레드 클로저에서 `move` 빼기 / 이동 뒤 사용하기

> 검증: 미실행 (Rust 미설치 상태에서 작성. `cd exercises/02_thread_move_closure && cargo build`로 확인할 것)

## 실험 A — `move` 제거

```rust
thread::spawn(|| println!("From thread: {:?}", list))
    .join()
    .unwrap();
```

예상 에러: `error[E0373]: closure may outlive the current function, but it borrows `list`, which is owned by the current function`

- 클로저 본문은 `list`를 읽기만 하므로 `move`가 없으면 `&list`로 캡처한다.
- `thread::spawn`은 클로저에 `'static` 수명을 요구한다(새 스레드가 `main`보다 오래 살 수 있음). `&list`는 `main`의 지역 변수를 가리키므로 이 요구를 못 맞춘다.
- 컴파일러는 `help: to force the closure to take ownership of `list` (and any other referenced variables), use the `move` keyword`처럼 `move ||`를 제안한다. 이 예제에서는 `.join()`을 바로 호출하지만, 컴파일러는 그 사실로 수명을 판단하지 않는다(시그니처만 본다).

## 실험 B — `move` 유지, 정의 뒤 `list` 사용

```rust
thread::spawn(move || println!("From thread: {:?}", list))
    .join()
    .unwrap();
println!("After thread: {:?}", list); // 추가한 줄
```

예상 에러: `error[E0382]: borrow of moved value: `list``

- `move` 클로저가 `list`(`Vec<i32>`, `Copy` 아님)의 소유권을 가져갔다. 에러는 `value moved into closure here`로 `move ||` 위치를, `variable moved due to use in closure`로 클로저 본문의 `list`를 가리킨다.
- `let list` 줄에는 `move occurs because `list` has type `Vec<i32>`, which does not implement the `Copy` trait` 설명이 붙는다.

## 정리

| 실험 | 에러 | 막는 위험 |
|---|---|---|
| A | E0373 | 스레드가 이미 해제된 `main`의 스택 데이터를 읽는 dangling 참조 |
| B | E0382 | 소유권이 넘어간 값(스레드 쪽에서 해제될 수 있음)을 원래 쪽에서 다시 쓰는 use-after-move |

둘 다 함께 쓰고 싶으면 `list.clone()`을 넘기거나, 16장의 `Arc<T>`로 소유권을 나눈다.
