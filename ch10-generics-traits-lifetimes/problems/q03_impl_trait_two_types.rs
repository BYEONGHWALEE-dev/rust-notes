// 문제 q03 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 10.2 트레이트로 공통된 동작 정의하기 (트레이트를 구현하는 타입을 반환하기)
// 질문: 이 코드는 컴파일되지 않는다. 에러를 예측하고, 서로 다른 방법 2가지 이상으로 고친 뒤 각 방법의 트레이드오프를 설명하라.
trait Shape {
    fn area(&self) -> f64;
}

struct Square {
    side: f64,
}

struct Circle {
    radius: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14 * self.radius * self.radius
    }
}

fn make_shape(round: bool) -> impl Shape {
    if round {
        Circle { radius: 1.0 }
    } else {
        Square { side: 2.0 }
    }
}

fn main() {
    println!("{}", make_shape(true).area());
    println!("{}", make_shape(false).area());
}
