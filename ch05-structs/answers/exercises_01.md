# 과제 01 모범 답안 — `can_hold` 메서드

> 검증: 미실행 (Rust 미설치 상태에서 작성. `exercises/01_rectangle_can_hold`에서 `cargo run`으로 확인할 것)

## 답안

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn can_hold_rotated(&self, other: &Rectangle) -> bool {
        self.can_hold(other)
            || (self.width > other.height && self.height > other.width)
    }

    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

fn main() {
    let rect1 = Rectangle { width: 30, height: 50 };
    let rect2 = Rectangle { width: 10, height: 40 };
    let rect3 = Rectangle { width: 60, height: 45 };

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));

    let sq = Rectangle::square(20);
    println!("{:?} area = {}", sq, sq.area());
    println!("rotated: {}", Rectangle { width: 50, height: 30 }.can_hold_rotated(&rect2));
}
```

예상 출력:

```text
Can rect1 hold rect2? true
Can rect1 hold rect3? false
Rectangle { width: 20, height: 20 } area = 400
rotated: true
```

(`50x30` 사각형은 `10x40`을 그대로는 못 담지만(30 < 40), 돌리면 `40 < 50`, `10 < 30`이라 담는다.)

## 포인트

- `&self`: 읽기만 하므로 불변 참조자. `self`로 받으면 `rect1.can_hold(..)` 한 번 호출 뒤 `rect1`이 이동해 다시 못 쓴다.
- `other: &Rectangle`: 호출부가 `&rect2`를 넘기고, 읽기만 하며, 호출 뒤에도 `main`이 `rect2`를 계속 소유해야 하므로 불변 참조자가 맞다.
- 비교를 `>`로 할지 `>=`로 할지는 '완전히 들어간다'의 정의 문제다. 책(예제 5-15)은 `>`를 쓴다.
- `square`는 `self`가 없으므로 메서드가 아니라 연관 함수이고, `Rectangle::square(20)`처럼 `::`로 부른다.
