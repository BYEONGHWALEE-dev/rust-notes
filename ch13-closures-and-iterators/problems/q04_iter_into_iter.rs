// 문제 q04 — 유형: 컴파일될까? | 난이도: ★★☆ | 관련 절: 13.2 반복자로 일련의 아이템들 처리하기
// 실행: rustc --edition 2021 q04_iter_into_iter.rs && ./q04_iter_into_iter
// 질문: 이 코드는 컴파일되는가? 안 된다면 에러가 나는 줄(주석 번호)과 이유를 적어라.
//       각 반복문에서 `n`의 타입도 적어 보라.

fn main() {
    let mut names = vec![String::from("ferris"), String::from("corro")];

    for n in names.iter_mut() {          // (1)
        n.push('!');
    }

    for n in names.iter() {              // (2)
        println!("{n}");
    }

    let total: usize = names
        .into_iter()                     // (3)
        .map(|n| n.len())
        .sum();

    println!("total = {total}");
    println!("count = {}", names.len()); // (4)
}
