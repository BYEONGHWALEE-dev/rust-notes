// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | 관련 절: 5.1 구조체 정의 및 인스턴트화
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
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

    user1.email = String::from("crab@example.com");
    println!("{} {}", user1.username, user1.email);
}
