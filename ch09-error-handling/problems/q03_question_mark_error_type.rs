// 문제 q03 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 9.2 Result로 복구 가능한 에러 처리하기 (? 연산자를 이용한 에러 전파의 숏컷)
// 질문: 이 코드는 컴파일되지 않는다. 에러를 예측하고, 서로 다른 방법 2가지 이상으로 고친 뒤 각 방법의 트레이드오프를 설명하라.
fn read_age(input: &str) -> Result<u8, String> {
    let age: u8 = input.trim().parse()?;
    if age > 150 {
        return Err(String::from("나이가 너무 큽니다"));
    }
    Ok(age)
}

fn main() {
    println!("{:?}", read_age("30"));
    println!("{:?}", read_age("abc"));
}
