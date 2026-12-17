// 과제 01 — 화씨 온도와 섭씨 온도 간 변환하기
// 출처: 3.5 제어 흐름 > 정리
//
// 할 일
// - 화씨(°F)를 섭씨(°C)로, 섭씨를 화씨로 바꾸는 함수를 각각 만든다.
//   공식: C = (F - 32) × 5 / 9,  F = C × 9 / 5 + 32
// - 3장에서 배운 것(변수, f64, 함수와 반환 값, if, 루프)만으로 짠다.
// - 여러 값을 루프로 돌며 변환 결과를 출력해 본다.
//
// 더 해 보기
// - 2장 추리 게임처럼 표준 입력에서 숫자를 읽어 변환한다.
// - 정수(i32)로 계산하면 결과가 어떻게 달라지는지 비교한다.

// fn main() {
//     let mut init_var : u16; 
//     let mut convert_to_seob : u16;

//     io::stdin()
//         .readline(&mut init_var)
//         .expect("Failed to read line");

//     if(init_var < 0){
//         println!("Cannot be minus");
//     }

//     convert_to_seob = convert_to_seob(init_var);

//     println!(convert_to_seob);
// }

// fn convert_to_seob(i32 temp){
//     return (temp - 32) * 5 / 9;
// }

// fn convert_to_hwa(i32 temp){
//     return temp * 9 / 5 + 32; 
// }

// 문제점
// 1. use std::io 가 없음.
// 2. read_line 함수는 숫자를 읽어올 수 없음, 문자열만 읽어올수 있으.ㅁ
// 3. read_line은 끝에 \n 이 딸려나오기 때문에 변환하기 전에 .trim 으로 업애줘야 함.
// 4. 함수명과 변수명이 같다.
// 5. 함수 매개변수 문법이 C 스타일이다.
// 6. 그리고 float 를 사용해야 나누기 할때 나머지가 버려지지 않음.

use std::io;

fn main() {
    
    println!("화씨 온도를 입력하세요: ");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let fahrenheit: f64 = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("숫자 입력하라고");
            return;
        }
    }

    let celcius = convert_to_seob(fahrenheit);
    println("{fahrenheit}, {celcius}");
}

fn convert_to_seob(temp: f64) -> f64 {
    (temp - 32.0) * 5.0 / 9.0
}