// 문제 q06 — 유형: 고쳐 보세요 | 난이도: ★☆☆ | 관련 절: 8.3 해시맵에 서로 연관된 키와 값 저장하기 (해시맵과 소유권)
// 질문: 이 코드는 컴파일되지 않는다. 에러를 예측하고, 서로 다른 방법 2가지 이상으로 고친 뒤 각 방법의 트레이드오프를 설명하라.
use std::collections::HashMap;

fn main() {
    let name = String::from("Blue");
    let score = 10;

    let mut scores = HashMap::new();
    scores.insert(name, score);

    println!("{} 팀: {}", name, score);
    println!("팀 수: {}", scores.len());
}
