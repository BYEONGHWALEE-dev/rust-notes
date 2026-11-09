// 문제 q05 — 유형: 컴파일될까? | 난이도: ★★★ | 관련 절: 6.2 match 제어 흐름 구조 (값을 바인딩하는 패턴)
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
fn main() {
    let msg: Option<String> = Some(String::from("hello"));

    match msg {
        Some(s) => println!("got {}", s),
        None => println!("nothing"),
    }

    println!("{:?}", msg);
}
