// 문제 q03 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 6.1 열거형 정의하기 (Option 열거형이 널 값보다 좋은 점들)
// 질문: 이 코드는 컴파일되지 않는다. 에러를 예측하고, 서로 다른 방법 2가지 이상으로 고친 뒤 각 방법의 트레이드오프를 설명하라.
fn total_price(base: i32, discount: Option<i32>) -> i32 {
    base - discount
}

fn main() {
    println!("{}", total_price(1000, Some(200)));
    println!("{}", total_price(1000, None));
}
