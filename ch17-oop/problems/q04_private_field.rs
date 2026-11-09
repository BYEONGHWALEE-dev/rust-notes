// 문제 q04 — 유형: 컴파일될까? | 난이도: ★☆☆ | 관련 절: 17.1 상세 구현을 은닉하는 캡슐화
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
mod stats {
    pub struct AveragedCollection {
        list: Vec<i32>,
        average: f64,
    }

    impl AveragedCollection {
        pub fn new() -> AveragedCollection {
            AveragedCollection { list: Vec::new(), average: 0.0 }
        }

        pub fn add(&mut self, value: i32) {
            self.list.push(value);
            self.update_average();
        }

        pub fn average(&self) -> f64 {
            self.average
        }

        fn update_average(&mut self) {
            let total: i32 = self.list.iter().sum();
            self.average = total as f64 / self.list.len() as f64;
        }
    }
}

fn main() {
    let mut c = stats::AveragedCollection::new();
    c.add(2);
    c.add(4);
    c.list.push(100);
    println!("{}", c.average());
}
