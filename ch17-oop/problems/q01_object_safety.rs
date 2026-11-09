// 문제 q01 — 유형: 컴파일될까? | 난이도: ★★☆ | 관련 절: 17.2 트레이트 객체 / 17.3 상태 패턴의 장단점(객체 안전성)
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
trait Shape {
    fn area(&self) -> f64;
    fn duplicate(&self) -> Self;
}

struct Circle {
    r: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.r * self.r
    }

    fn duplicate(&self) -> Self {
        Circle { r: self.r }
    }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle { r: 1.0 })];
    for s in shapes.iter() {
        println!("{}", s.area());
    }
}
