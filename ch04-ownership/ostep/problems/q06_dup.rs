// 문제 q06 — 유형: 구현 | 난이도: ★★☆ | OSTEP 14.2 malloc(strlen(s) + 1) / 14.4 Forgetting To Allocate
// 질문: C에서 strdup·문자열 이어 붙이기를 하려면 malloc(strlen(a) + strlen(b) + 1)을 손으로 계산하고,
//       호출자가 나중에 free해야 한다. Rust로 두 함수를 채워라. 크기 계산과 해제는 누가 하는가?
//   - dup(s): s를 복사한 새 String을 돌려준다(소유권은 호출자에게).
//   - concat(a, b): a 뒤에 b를 붙인 새 String. a, b는 빌리기만 한다(호출 뒤에도 a를 쓸 수 있어야 함).
// 확인: rustc --edition 2021 q06_dup.rs && ./q06_dup   → "ok"
fn dup(s: &str) -> String {
    let new_s = s;
    new_s.to_string()
}

fn concat(a: &str, b: &str) -> String {
    let mut new_a = a.to_string();
    new_a.push_str(b);
    new_a
}

fn main() {
    let a = String::from("rust");
    let b = "-ostep";
    let d = dup(&a);
    let c = concat(&a, b);
    assert_eq!(d, "rust");
    assert_eq!(c, "rust-ostep");
    assert_eq!(a, "rust");
    println!("ok");
}
