// 책 과제 01 — 비공개 필드 seasonal_fruit 수정해 보기 (7.3절, 예제 7-9)
//
// 원문: "`seasonal_fruit` 필드를 수정하는 코드의 주석을 한번 해제하여 어떤 에러가 발생하는지 확인해 보세요!"
//
// 할 일:
// 1. 예제 7-9(examples/listing-07-09/src/lib.rs)의 `mod back_of_house`와 `eat_at_restaurant`를
//    이 파일에 직접 타이핑한다. 바이너리 크레이트이므로 main에서 eat_at_restaurant()를 호출한다.
// 2. `cargo run`으로 정상 동작을 확인한다.
// 3. `meal.seasonal_fruit = String::from("blueberries");` 줄의 주석을 해제하고 `cargo build`한다.
//    에러 코드와 메시지를 기록한다.
// 4. 대입이 아니라 읽기(`println!("{}", meal.seasonal_fruit);`)만 해도 에러가 나는지 확인한다.
// 5. Breakfast::summer 같은 공개 연관 함수 없이 eat_at_restaurant에서
//    `back_of_house::Breakfast { toast: ..., seasonal_fruit: ... }`로 직접 만들 수 있는지 시도한다.
// 6. 비공개 필드를 바깥에서 읽을 수 있게 하는 방법을 두 가지 생각해 보고 하나를 구현한다.

fn main() {}
