// 문제 q03 — 유형: 컴파일될까? | 난이도: ★☆☆ | OSTEP 16.2 Which Segment Are We Referring To? / Rust 18.2 반박 가능성, 18.3 패턴 문법
// 질문: 이 코드는 컴파일될까? 안 된다면 어느 줄에서 무슨 에러가 나나?
//       같은 일을 하는 C 의 switch(default 없음)는 어떻게 되나? 두 가지 이상의 고치는 방법을 말하라.
// 확인: rustc --edition 2021 q03_match_exhaustive.rs

fn segment_name(va: u16) -> &'static str {
    match (va >> 12) & 0b11 {
        0b00 => "code",
        0b01 => "heap",
        0b11 => "stack",
    }
}

fn main() {
    for va in [100u16, 4200, 15360, 8192] {
        println!("{} -> {}", va, segment_name(va));
    }
}
