// 문제 q05 — 유형: 컴파일될까? | 난이도: ★★★ | 관련 절: 10.3 라이프타임으로 참조자의 유효성 검증하기 (라이프타임의 측면에서 생각하기)
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜? 컴파일된다면 출력은?
fn longest<'a>(x: &'a str, y: &str) -> &'a str {
    println!("y = {}", y);
    x
}

fn main() {
    let s1 = String::from("long string");
    let result;
    {
        let s2 = String::from("xyz");
        result = longest(s1.as_str(), s2.as_str());
    }
    println!("result = {}", result);
}
