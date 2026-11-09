// 문제 q05 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 8.3 해시맵에 서로 연관된 키와 값 저장하기 (해시맵 업데이트하기)
// 질문: 이 코드는 컴파일된다. 실행하면 무엇이 출력될까?
use std::collections::HashMap;

fn main() {
    let text = "a b a c b a";
    let mut counts = HashMap::new();
    for w in text.split_whitespace() {
        let c = counts.entry(w).or_insert(0);
        *c += 1;
    }
    println!("{:?}", counts.get("a"));
    println!("{:?}", counts.get("z"));

    let mut m = HashMap::new();
    m.insert("k", 1);
    m.insert("k", 2);
    m.entry("k").or_insert(3);
    m.entry("j").or_insert(4);
    println!("{} {} {}", m["k"], m["j"], m.len());
}
