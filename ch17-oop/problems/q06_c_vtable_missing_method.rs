// 문제 q06 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 17.2 트레이트 객체 / 17.1 객체는 데이터와 동작을 담습니다
// 질문: (1) 아래 C 코드는 실행하면 어떻게 되나?
//       (2) 같은 구조를 Rust 트레이트 객체로 쓴 아래 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
//
// /* C: 함수 포인터 구조체로 흉내 낸 "인터페이스" */
// #include <stdio.h>
//
// struct DrawOps {
//     void (*draw)(void *self);
//     int  (*width)(void *self);
// };
//
// struct Button { const char *label; };
// void button_draw(void *self) { printf("[%s]\n", ((struct Button *)self)->label); }
//
// int main(void) {
//     struct DrawOps button_ops = { .draw = button_draw };   /* width는 지정 안 함 */
//     struct Button b = { "OK" };
//     button_ops.draw(&b);
//     printf("width = %d\n", button_ops.width(&b));
//     return 0;
// }

trait Draw {
    fn draw(&self) -> String;
    fn width(&self) -> u32;
}

struct Button {
    label: String,
}

impl Draw for Button {
    fn draw(&self) -> String {
        format!("[{}]", self.label)
    }
}

fn main() {
    let b: Box<dyn Draw> = Box::new(Button { label: String::from("OK") });
    println!("{}", b.draw());
    println!("width = {}", b.width());
}
