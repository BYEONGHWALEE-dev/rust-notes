// 문제 q07 — 유형: 컴파일될까? | 난이도: ★★★ | 관련 절: 4.3 슬라이스 타입
// 질문: 이 코드는 컴파일될까? 된다면 출력은? 안 된다면 몇 번째 줄에서 왜?
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

fn main() {
    let mut s = String::from("hello world");

    let word = first_word(&s);
    println!("{word}");

    s.clear();

    let word2 = first_word(&s); // 여기서 문제가 발생한다. 왜냐하면 s 는 가변 참조를 사용 &s 에서 불변 참조를 사용하기 때문에 가변참조 사용법 칙을 어기게 되는셈.
    println!("[{word2}]");
}
