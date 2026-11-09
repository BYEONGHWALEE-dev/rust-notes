// 문제 q02 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 17.2 트레이트 객체는 동적 디스패치를 수행합니다
// 질문: 이 프로그램은 무엇을 출력할까?
trait Animal {
    fn name(&self) -> String;

    fn speak(&self) -> String {
        format!("{} makes a sound", self.name())
    }

    fn intro(&self) -> String {
        format!("[{}] {}", self.name(), self.speak())
    }
}

struct Dog;
struct Cat;

impl Animal for Dog {
    fn name(&self) -> String {
        String::from("Dog")
    }

    fn speak(&self) -> String {
        String::from("Woof")
    }
}

impl Animal for Cat {
    fn name(&self) -> String {
        String::from("Cat")
    }
}

fn main() {
    let zoo: Vec<Box<dyn Animal>> = vec![Box::new(Cat), Box::new(Dog)];
    for animal in zoo.iter() {
        println!("{}", animal.intro());
    }
}
