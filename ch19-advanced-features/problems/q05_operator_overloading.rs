// 문제 q05 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 19.2 기본 제네릭 타입 매개변수와 연산자 오버로딩
// 질문: 이 프로그램은 무엇을 출력할까? (3줄)
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Add<i32> for Point {
    type Output = Point;

    fn add(self, k: i32) -> Point {
        Point {
            x: self.x + k,
            y: self.y + k,
        }
    }
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = Point { x: 10, y: 20 };
    let k: i32 = 5;

    let c = a + b + k;
    println!("{:?}", c);
    println!("{:?}", a);
    println!("{}", a + b == Point { x: 11, y: 22 });
}
