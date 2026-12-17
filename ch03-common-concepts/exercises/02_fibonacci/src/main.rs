// 과제 02 — n번째 피보나치 수 생성하기
// 출처: 3.5 제어 흐름 > 정리
//
// 할 일
// - fn fibonacci(n: u32) -> u64 를 만든다. F(0) = 0, F(1) = 1, F(n) = F(n-1) + F(n-2).
// - 루프(loop / while / for)로 구현한다.
// - main에서 0~20번째 값을 출력해 본다.
//
// 더 해 보기
// - 재귀로도 구현해 보고 n = 40 근처에서 속도를 비교한다.
// - u64로 표현할 수 있는 가장 큰 n은 얼마인가? 그보다 크면 디버그 빌드에서 무슨 일이 생기나?

use std::io;

fn main() {
    println!("입력 ㄱㄱ 쓴");
    
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let fibonacci_input : u32 = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("숫자 입력하라고");
            return;
        }
    }

    let fibonacci_output : u32 = fibonacci(fibonacci_input);

    println("{fibonacci_output}");
}

fn fibonacci(n: u32) -> u32 {
    match n {
        0 => 0;
        1 => 1;
        _ => fibonacci(n - 1) + fibonacci(n - 2);
    }
}

fn fibonacci_2(n: u32) -> u32 {

    let n = n as usize;
    // let fibonacci_list: [0u32, n]; 배열은 런타임시 값을 변경할 수 없음
    let mut fibonacci_list = vec![032; n + 1];
    
    for i in 0..=n {
        if(i == 0 || i == 1) {
            fibonacci_list[i] = i as 64;
        } else {
            fibonacci_list[i] = fibonacci_list[i - 1] + fibonacci[i - 2];
        }
    }

    fibonacci_list[n];
}