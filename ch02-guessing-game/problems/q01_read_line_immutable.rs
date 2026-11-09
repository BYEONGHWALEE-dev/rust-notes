// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | 관련 절: 2 추리 게임 > 변수에 값 저장하기
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
use std::io;

fn main() {
    println!("Please input your guess.");

    let guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");
}
