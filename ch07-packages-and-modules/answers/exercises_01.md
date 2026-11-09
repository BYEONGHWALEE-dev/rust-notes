# 책 과제 01 모범 답안 — 비공개 필드 seasonal_fruit 수정해 보기

> 검증: 미실행 (Rust 미설치 상태에서 작성. `cd exercises/01_breakfast_private_field && cargo build`로 확인할 것)

## 1~2. 기본 코드 (바이너리 크레이트 버전)

```rust
mod back_of_house {
    pub struct Breakfast {
        pub toast: String,
        seasonal_fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from("peaches"),
            }
        }
    }
}

fn eat_at_restaurant() {
    let mut meal = back_of_house::Breakfast::summer("Rye");
    meal.toast = String::from("Wheat");
    println!("I'd like {} toast please", meal.toast);

    // meal.seasonal_fruit = String::from("blueberries");
}

fn main() {
    eat_at_restaurant();
}
```

출력: `I'd like Wheat toast please`
(주석 상태에서는 `seasonal_fruit`를 아무도 읽지 않으므로 `field is never read` 경고가 날 수 있다.)

## 3. 주석 해제 시 에러

```
error[E0616]: field `seasonal_fruit` of struct `Breakfast` is private
  --> src/main.rs:22:10
   |
22 |     meal.seasonal_fruit = String::from("blueberries");
   |          ^^^^^^^^^^^^^^ private field
```

줄 번호는 직접 타이핑한 코드에 따라 다르다. 핵심은 E0616과 `private field`다.

## 4. 읽기만 해도 에러

`println!("{}", meal.seasonal_fruit);`도 같은 E0616이다. 비공개 필드는 쓰기뿐 아니라 읽기도 막힌다. C++의 `private`과 같고, C에는 이런 장치가 없다.

## 5. 구조체 리터럴로 직접 생성

```rust
let meal = back_of_house::Breakfast {
    toast: String::from("Rye"),
    seasonal_fruit: String::from("peaches"),
};
```

에러 E0451 `field `seasonal_fruit` of struct `Breakfast` is private`. 비공개 필드가 하나라도 있으면 모듈 밖에서는 구조체 리터럴로 만들 수 없다. 그래서 책이 "공개 연관 함수를 반드시 제공해야 한다"고 말한다.

## 6. 비공개 필드를 바깥에서 읽게 하는 방법

1. 필드를 `pub`으로 바꾼다: `pub seasonal_fruit: String,`
   - 단점: 읽기뿐 아니라 쓰기도 열린다. "고객은 과일을 고를 수 없다"는 규칙이 깨진다.
2. 읽기 전용 메서드(getter)를 둔다.
   ```rust
   impl Breakfast {
       pub fn seasonal_fruit(&self) -> &str {
           &self.seasonal_fruit
       }
   }
   ```
   - 사용: `println!("과일: {}", meal.seasonal_fruit());`
   - 장점: 읽기만 허용하고 쓰기는 계속 막는다. 나중에 내부 표현을 바꿔도 메서드 시그니처만 지키면 된다.

## 내 풀이 기록
- 내 예측:
- 실제 결과:
- 왜 달랐나:
