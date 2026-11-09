# 과제 03 모범 답안 — 'The Twelve Days of Christmas' 가사

> 검증: 미실행 (Rust 미설치 상태에서 작성. `exercises/03_twelve_days_of_christmas`에서 `cargo run`으로 확인할 것)

## 답안

```rust
fn main() {
    let ordinals = [
        "first", "second", "third", "fourth", "fifth", "sixth",
        "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth",
    ];
    let gifts = [
        "A partridge in a pear tree",
        "Two turtle doves",
        "Three French hens",
        "Four calling birds",
        "Five golden rings",
        "Six geese a-laying",
        "Seven swans a-swimming",
        "Eight maids a-milking",
        "Nine ladies dancing",
        "Ten lords a-leaping",
        "Eleven pipers piping",
        "Twelve drummers drumming",
    ];

    for day in 0..12 {
        println!("On the {} day of Christmas my true love sent to me", ordinals[day]);

        for gift in (0..=day).rev() {
            if gift == 0 && day > 0 {
                println!("And a partridge in a pear tree");
            } else {
                println!("{}", gifts[gift]);
            }
        }

        println!();
    }
}
```

둘째 절 출력:

```text
On the second day of Christmas my true love sent to me
Two turtle doves
And a partridge in a pear tree
```

## 포인트

- 반복되는 부분(날짜 서수, 선물 목록)을 배열로 빼고, 바뀌는 부분(몇 번째 날인지)만 루프 변수로 둔다. 이것이 원문이 말한 '노래의 반복성을 활용'이다.
- `day`가 `ordinals[day]`로 인덱스에 쓰이므로 타입이 `usize`로 추론된다. `gift`도 같다.
- `(0..=day).rev()`: 오늘 선물부터 첫째 날 선물까지 거꾸로 센다. 책 3.5의 `(1..4).rev()`와 같은 모양이다.
- `println!()`은 빈 줄을 찍는다.
- 배열 길이(12)와 루프 범위(`0..12`)가 어긋나면 인덱스 범위 초과로 런타임 panic이 난다. C처럼 쓰레기 값을 읽지 않는다(3.2 '유효하지 않은 배열 요소에 대한 접근').
