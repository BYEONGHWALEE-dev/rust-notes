// 문제 q07 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 18.3 다중 패턴 / 18.1 match 갈래
// 질문: (1) 아래 C 코드는 level 1~4에 대해 각각 무엇을 출력하나?
//       (2) 비슷하게 생긴 아래 Rust 코드는 컴파일될까? 된다면 무엇을 출력할까?
//
// /* C */
// void describe(int level) {
//     switch (level) {
//     case 1:
//         printf("low\n");
//     case 2:
//         printf("mid\n");
//         break;
//     case 3:
//         printf("high\n");
//     }
// }
// int main(void) {
//     for (int level = 1; level <= 4; level++) {
//         printf("%d:\n", level);
//         describe(level);
//     }
// }

fn describe(level: i32) -> &'static str {
    match level {
        1 => "low",
        1 | 2 => "mid",
        3 => "high",
        _ => "none",
    }
}

fn main() {
    for level in 1..=4 {
        println!("{}: {}", level, describe(level));
    }
}
