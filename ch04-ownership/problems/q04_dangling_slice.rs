// 문제 q04 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 4.2 참조와 대여 > 댕글링 참조 / 4.3 슬라이스
// 질문: 컴파일되지 않는다. 이유를 설명하고 두 가지 이상의 방법으로 고친 뒤 트레이드오프를 적어라.
fn make_greeting(s: &str) -> &str {
    &s[0..5] // 스코프를 빠져나가면 g => 가 가리키고 있는 s 구조체가 업서져버려서 Dangling 이 돼버림.
}

fn main() {
    let s = String::from("hello world");
    let g = make_greeting(&s);
    println!("{g}");
}