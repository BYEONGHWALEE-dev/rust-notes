// 문제 q06 — 유형: 고쳐 보세요 | 난이도: ★★★ | 관련 절: 9.2 Result로 복구 가능한 에러 처리하기 (? 연산자를 사용할 수 있는 곳)
// 질문: 이 코드는 컴파일되지 않는다. 에러를 예측하고, 서로 다른 방법 2가지 이상으로 고친 뒤 각 방법의 트레이드오프를 설명하라.
//       고친 뒤에도 "빈 입력"과 "숫자가 아님"을 호출자가 구분할 수 있으면 더 좋다.
fn first_number(text: &str) -> Result<i32, std::num::ParseIntError> {
    let first = text.split_whitespace().next()?;
    let n: i32 = first.parse()?;
    Ok(n)
}

fn main() {
    println!("{:?}", first_number("42 apples"));
    println!("{:?}", first_number("   "));
    println!("{:?}", first_number("many apples"));
}
