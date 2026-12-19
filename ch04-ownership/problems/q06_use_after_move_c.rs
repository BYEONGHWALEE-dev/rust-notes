// 문제 q06 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 4.1 소유권이 뭔가요? > 소유권과 함수
// 질문: (1) 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
//       (2) 같은 구조를 C로 짜면(consume이 free(buf)를 호출하고 main이 그 뒤에 buf를 출력) 어떤 버그가 되나?
//           main도 끝에서 free(buf)를 한다면?
//       (3) Rust는 이 버그들을 어떻게 막는가?
fn consume(s: String) {
    println!("consume: {s}");
}

fn main() {
    let s = String::from("data");
    consume(s);
    println!("main: {s}"); // 여기서 문제가 발생함 왜냐하면 s 는 함수 쪽으로 소유권이 넘어가고 스코프가 벗어나면서 없어짐. s 사용못해
}
