// 문제 q03 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 17.2 트레이트 객체를 사용하여 다른 타입의 값 허용하기
// 질문: Button과 SelectBox를 한 화면에 그리고 싶다. 이 코드는 컴파일되지 않는다.
//       몇 번째 줄에서 왜 막히는지 설명하고, 해법을 2가지 이상 제시하라.
trait Draw {
    fn draw(&self) -> String;
}

struct Button {
    label: String,
}

struct SelectBox {
    options: Vec<String>,
}

impl Draw for Button {
    fn draw(&self) -> String {
        format!("[{}]", self.label)
    }
}

impl Draw for SelectBox {
    fn draw(&self) -> String {
        format!("<{}>", self.options.join("|"))
    }
}

struct Screen<T: Draw> {
    components: Vec<T>,
}

impl<T: Draw> Screen<T> {
    fn run(&self) {
        for c in self.components.iter() {
            println!("{}", c.draw());
        }
    }
}

fn main() {
    let screen = Screen {
        components: vec![
            Button { label: String::from("OK") },
            SelectBox { options: vec![String::from("Yes"), String::from("No")] },
        ],
    };
    screen.run();
}
