// 문제 q04 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 19.2 뉴타입 패턴을 사용하여 외부 타입에 외부 트레이트 구현하기
// 질문: Vec<String>을 {}로 출력하고 싶다. 이 코드는 컴파일되지 않는다.
//       몇 번째 줄에서 왜 막히는지 설명하고, 해법을 2가지 이상 제시하라.
use std::fmt;

impl fmt::Display for Vec<String> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}]", self.join(", "))
    }
}

fn main() {
    let v = vec![String::from("hello"), String::from("world")];
    println!("{}", v);
}
