// 문제 q04 — 유형: 컴파일될까? | 난이도: ★★☆ | 관련 절: 5.3 메서드 문법 > 메서드 정의하기
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Self {
        Self { count: 0 }
    }

    fn increment(&mut self) {
        self.count += 1;
    }

    fn get(&self) -> u32 {
        self.count
    }
}

fn main() {
    let c = Counter::new();
    println!("{}", c.get());
    c.increment();
    println!("{}", c.get());
}
