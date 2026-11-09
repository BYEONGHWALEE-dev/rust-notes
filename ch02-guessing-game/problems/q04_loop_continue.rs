// 문제 q04 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 2 추리 게임 > 반복문을 이용하여 여러 번의 추리 허용하기
// 질문: 컴파일해 실행하면 무엇이 몇 줄 출력될까?
use std::cmp::Ordering;

fn main() {
    let secret_number = 50;
    let mut guess = 0;

    loop {
        guess = guess + 20;

        match guess.cmp(&secret_number) {
            Ordering::Less => {
                println!("Too small! {guess}");
                continue;
            }
            Ordering::Greater => {
                println!("Too big! {guess}");
                break;
            }
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }

    println!("end {guess}");
}
