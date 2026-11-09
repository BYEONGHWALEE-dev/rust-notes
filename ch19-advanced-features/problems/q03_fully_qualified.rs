// 문제 q03 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 19.2 모호성 방지를 위한 완전 정규화 문법
// 질문: 이 프로그램은 무엇을 출력할까? (6줄)
trait Pilot {
    fn fly(&self) -> String;
}

trait Wizard {
    fn fly(&self) -> String;
}

struct Human;

impl Pilot for Human {
    fn fly(&self) -> String {
        String::from("captain speaking")
    }
}

impl Wizard for Human {
    fn fly(&self) -> String {
        String::from("up!")
    }
}

impl Human {
    fn fly(&self) -> String {
        String::from("waving arms")
    }
}

trait Animal {
    fn baby_name() -> String;
}

struct Dog;

impl Dog {
    fn baby_name() -> String {
        String::from("Spot")
    }
}

impl Animal for Dog {
    fn baby_name() -> String {
        String::from("puppy")
    }
}

fn main() {
    let person = Human;
    println!("{}", person.fly());
    println!("{}", Wizard::fly(&person));
    println!("{}", Human::fly(&person));
    println!("{}", <Human as Pilot>::fly(&person));
    println!("{}", Dog::baby_name());
    println!("{}", <Dog as Animal>::baby_name());
}
