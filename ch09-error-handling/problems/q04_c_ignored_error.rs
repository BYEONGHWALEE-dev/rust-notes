// 문제 q04 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 9.2 Result로 복구 가능한 에러 처리하기
// 질문: 아래 C 코드와 같은 일을 하는 Rust 코드다.
//   C:  const char *input = "12a";
//       int n = atoi(input);
//       printf("%d\n", n * 2);
// (1) C 버전은 무엇을 출력할까? 에러가 났다는 사실을 프로그램이 알 수 있을까?
// (2) 이 Rust 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
fn main() {
    let input = "12a";
    let n: i32 = input.parse();
    println!("{}", n * 2);
}
