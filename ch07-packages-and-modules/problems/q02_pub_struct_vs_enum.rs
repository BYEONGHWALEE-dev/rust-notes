// 문제 q02 — 유형: 컴파일될까? | 난이도: ★★☆ | 관련 절: 7.3 경로를 사용하여 모듈 트리의 아이템 참조하기 (구조체, 열거형 공개하기)
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜? (에러가 여러 개라면 모두)
mod kitchen {
    pub enum Appetizer {
        Soup,
        Salad,
    }

    pub struct Order {
        pub dish: String,
        table: u32,
    }
}

fn main() {
    let a = kitchen::Appetizer::Soup;
    let o = kitchen::Order {
        dish: String::from("pasta"),
        table: 3,
    };
    println!("{}", o.dish);
}
