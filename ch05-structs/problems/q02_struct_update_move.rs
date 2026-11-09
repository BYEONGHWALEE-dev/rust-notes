// 문제 q02 — 유형: 컴파일될까? | 난이도: ★★★ | 관련 절: 5.1 > 구조체 업데이트 문법 사용하기
// 질문: A, B, C 세 줄 중 컴파일 에러가 나는 줄은 어느 것인가? 각 줄에 대해 이유를 설명하라.
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    let user1 = User {
        active: true,
        username: String::from("ferris"),
        email: String::from("ferris@example.com"),
        sign_in_count: 1,
    };

    let user2 = User {
        email: String::from("crab@example.com"),
        ..user1
    };

    println!("{} {}", user2.email, user2.sign_in_count);
    println!("{}", user1.active); // A
    println!("{}", user1.email); // B
    println!("{}", user1.username); // C
}
