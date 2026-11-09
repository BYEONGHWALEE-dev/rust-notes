// 문제 q04 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 18.3 패턴에서 값 무시하기 (_로 시작하는 이름) / 18.1 match 갈래
// 질문: 이 코드는 컴파일되지 않는다. 몇 번째 줄에서 왜 막히는지 설명하고,
//       마지막 줄의 출력을 유지하면서 컴파일되게 하는 방법을 2가지 이상 제시하라.
fn main() {
    let maybe_name: Option<String> = Some(String::from("Ferris"));

    match maybe_name {
        Some(name) => println!("hello, {}", name),
        None => println!("no name"),
    }

    println!("still have: {:?}", maybe_name);
}
