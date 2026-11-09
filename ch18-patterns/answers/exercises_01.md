# 과제 01 모범 답안 — msg 값 바꿔 보기

> 검증: 미실행 (Rust 미설치 상태에서 작성. 과제 디렉토리에서 `cargo run`으로 확인할 것)

## 배리언트별 출력

| `msg` | 출력 |
|---|---|
| `Message::Quit` | `The Quit variant has no data to destructure.` |
| `Message::Move { x: 3, y: -1 }` | `Move in the x direction 3 and in the y direction -1` |
| `Message::Write(String::from("hi"))` | `Text message: hi` |
| `Message::ChangeColor(0, 160, 255)` | `Change the color to red 0, green 160, and blue 255` |

`msg`를 한 배리언트로만 만들면 다른 배리언트를 생성하지 않았다는 dead_code 경고가 날 수 있다(동작에는 영향 없음).

## 확장: 모든 배리언트를 한 번에

```rust
fn main() {
    let msgs = vec![
        Message::Quit,
        Message::Move { x: 3, y: -1 },
        Message::Write(String::from("hi")),
        Message::ChangeColor(0, 160, 255),
    ];

    for msg in &msgs {
        match msg {
            Message::Quit => println!("The Quit variant has no data to destructure."),
            Message::Move { x, y } => {
                println!("Move in the x direction {x} and in the y direction {y}")
            }
            Message::Write(text) => println!("Text message: {text}"),
            Message::ChangeColor(r, g, b) => {
                println!("Change the color to red {r}, green {g}, and blue {b}")
            }
        }
    }

    println!("{} messages", msgs.len());
}
```

- `for msg in &msgs`로 참조를 순회하면 `match msg`의 패턴이 기본 바인딩 모드로 동작해 `text`는 `&String`, `x`는 `&i32`가 된다. `String`이 이동하지 않으므로 루프 뒤에 `msgs`를 다시 쓸 수 있다.
- `for msg in msgs`(값 순회)로 바꾸면 `text`가 `String`을 소유하고, 마지막 줄 `msgs.len()`은 E0382(이동된 값 사용)로 거부된다.
