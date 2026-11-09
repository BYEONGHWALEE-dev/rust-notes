// 문제 q02 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 2 추리 게임 > 비밀번호와 추릿값을 비교하기
// 질문: 컴파일되지 않는다. 몇 번째 줄에서 왜 실패하는지 설명하고, 두 가지 이상의 방법으로 고친 뒤 트레이드오프를 적어라.
use std::cmp::Ordering;
use std::io;

fn main() {
    let secret_number: u32 = 42;

    let mut guess = String::new();
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    match guess.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("You win!"),
    }
}
