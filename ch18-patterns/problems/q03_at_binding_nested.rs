// 문제 q03 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 18.3 구조체/열거형 해체하기, 매치 가드, @ 바인딩
// 질문: 이 프로그램은 무엇을 출력할까? (6줄)
enum Shape {
    Circle { r: u32 },
    Rect { w: u32, h: u32 },
}

fn describe(s: Shape) -> String {
    match s {
        Shape::Circle { r: small @ 0..=9 } => format!("small circle {}", small),
        Shape::Circle { r } => format!("circle {}", r),
        Shape::Rect { w, h } if w == h => format!("square {}", w),
        Shape::Rect { w: 1..=3, h } => format!("narrow rect h={}", h),
        Shape::Rect { w, .. } => format!("rect w={}", w),
    }
}

fn main() {
    let shapes = [
        Shape::Circle { r: 3 },
        Shape::Circle { r: 12 },
        Shape::Rect { w: 4, h: 4 },
        Shape::Rect { w: 2, h: 7 },
        Shape::Rect { w: 2, h: 2 },
        Shape::Rect { w: 8, h: 1 },
    ];

    for s in shapes {
        println!("{}", describe(s));
    }
}
