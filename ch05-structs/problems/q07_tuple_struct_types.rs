// 문제 q07 — 유형: 컴파일될까? | 난이도: ★☆☆ | 관련 절: 5.1 > 명명된 필드 없는 튜플 구조체를 사용하여 다른 타입 만들기
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

fn brightness(c: Color) -> i32 {
    (c.0 + c.1 + c.2) / 3
}

fn main() {
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);

    println!("{}", brightness(black));
    println!("{}", brightness(origin));
}
