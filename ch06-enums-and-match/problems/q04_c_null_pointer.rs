// 문제 q04 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 6.1 열거형 정의하기 (Option 열거형이 널 값보다 좋은 점들)
// 질문: 아래 C 코드와 같은 일을 하는 Rust 코드다.
//   C:  char *find_name(int id) { if (id == 1) return "Alice"; return NULL; }
//       int main(void) { char *name = find_name(2); printf("%zu\n", strlen(name)); }
// (1) C 버전은 실행하면 어떻게 될까? (2) 이 Rust 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
// (3) Rust는 C의 어떤 버그를 어느 시점에 막는가?
fn find_name(id: u32) -> Option<String> {
    if id == 1 {
        Some(String::from("Alice"))
    } else {
        None
    }
}

fn main() {
    let name = find_name(2);
    println!("이름 길이: {}", name.len());
}
