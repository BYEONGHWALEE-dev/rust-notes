// 문제 q03 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 5.3 메서드 문법
// 질문: 이 코드는 컴파일된다. 실행하면 무엇이 출력될까?
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn width(&self) -> bool {
        self.width > 0
    }

    fn scale_width(&mut self, k: u32) {
        self.width *= k;
    }
}

fn main() {
    let mut r = Rectangle::square(3);
    r.scale_width(2);

    println!("{} {} {}", r.area(), r.width(), r.width);
    println!("{:?}", r);
}
