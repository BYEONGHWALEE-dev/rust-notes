// 문제 q07 — 유형: 컴파일될까? | 난이도: ★★★ | 관련 절: 8.3 해시맵에 서로 연관된 키와 값 저장하기 (예전 값에 기초하여 값을 업데이트하기)
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<String, i32> = HashMap::new();
    stock.insert(String::from("apple"), 3);

    let apples = stock.entry(String::from("apple")).or_insert(0);
    *apples += 1;
    println!("품목 수: {}", stock.len());
    println!("사과: {}", apples);
}
