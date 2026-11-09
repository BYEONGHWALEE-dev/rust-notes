// 문제 q03 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 2 추리 게임 > 잘못된 입력값 처리하기
// 질문: 컴파일해 실행하면 무엇이 출력될까?
fn main() {
    let guess = "42\n";

    let a: u32 = match guess.parse() {
        Ok(num) => num,
        Err(_) => 0,
    };

    let b: u32 = match guess.trim().parse() {
        Ok(num) => num,
        Err(_) => 0,
    };

    let guess = "-3";

    let c: u32 = match guess.trim().parse() {
        Ok(num) => num,
        Err(_) => 999,
    };

    println!("{} {} {}", a, b, c);
}
