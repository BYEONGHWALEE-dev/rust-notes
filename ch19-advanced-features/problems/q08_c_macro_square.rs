// 문제 q08 — 유형: C 대응 | 난이도: ★★★ | 관련 절: 19.5 매크로 (macro_rules!를 사용한 선언적 매크로)
// 질문: (1) 아래 C 프로그램은 무엇을 출력하나?
//       (2) 비슷하게 만든 아래 Rust 매크로 프로그램은 무엇을 출력할까? (3줄)
//
// /* C */
// #include <stdio.h>
// #define SQUARE(x) x * x
// int main(void) {
//     printf("%d\n", SQUARE(2 + 1));
//     printf("%d\n", 100 / SQUARE(5));
//     return 0;
// }

macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

macro_rules! square_all {
    ( $( $x:expr ),* ) => {
        {
            let mut v = Vec::new();
            $(
                v.push(square!($x));
            )*
            v
        }
    };
}

fn main() {
    println!("{}", square!(2 + 1));
    println!("{}", 100 / square!(5));
    println!("{:?}", square_all![1, 2 + 1, -4]);
}
