// 문제 q02 — 유형: 출력 예측 | 난이도: ★★★ | 관련 절: 9.2 Result로 복구 가능한 에러 처리하기 (에러 전파하기, ? 연산자)
// 질문: 이 코드는 컴파일된다. 실행하면 무엇이 출력될까?
fn parse_sum(a: &str, b: &str) -> Result<i32, std::num::ParseIntError> {
    println!("parse {}", a);
    let x: i32 = a.parse()?;
    println!("parse {}", b);
    let y: i32 = b.parse()?;
    Ok(x + y)
}

fn last_char_of_first_line(text: &str) -> Option<char> {
    text.lines().next()?.chars().last()
}

fn main() {
    match parse_sum("10", "20") {
        Ok(v) => println!("ok {}", v),
        Err(_) => println!("err"),
    }
    match parse_sum("x", "20") {
        Ok(v) => println!("ok {}", v),
        Err(_) => println!("err"),
    }
    match parse_sum("5", " 7") {
        Ok(v) => println!("ok {}", v),
        Err(_) => println!("err"),
    }

    println!("{:?}", last_char_of_first_line("Hello\nWorld"));
    println!("{:?}", last_char_of_first_line(""));
    println!("{:?}", last_char_of_first_line("\nhi"));
}
