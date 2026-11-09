// 문제 q07 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 10.3 라이프타임으로 참조자의 유효성 검증하기 (구조체 정의에서 라이프타임 명시하기)
// 질문: 아래 C 코드와 같은 일을 하는 Rust 코드다.
//   C:  struct token { const char *text; size_t len; };
//       struct token tok;
//       {
//           char *line = strdup("let x = 5;");
//           tok.text = line; tok.len = 3;
//           free(line);
//       }
//       printf("%.*s\n", (int)tok.len, tok.text);
// (1) C 버전은 어떤 버그인가? 컴파일러가 잡아 줄까?
// (2) 이 Rust 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
struct Token<'a> {
    text: &'a str,
}

fn main() {
    let tok;
    {
        let line = String::from("let x = 5;");
        let first = line.split_whitespace().next().unwrap();
        tok = Token { text: first };
    }
    println!("{}", tok.text);
}
