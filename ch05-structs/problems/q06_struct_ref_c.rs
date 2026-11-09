// 문제 q06 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 5.1 > 구조체 데이터의 소유권
// 질문: (1) 이 코드는 컴파일될까? 안 된다면 어느 줄에서 왜?
//       (2) C에서 struct User { char *username; }에 함수 안의 지역 배열(char buf[32]) 주소를 넣고
//           그 구조체를 반환하면 어떤 버그가 되나?
//       (3) Rust는 그 버그를 어떻게 막는가? 5장까지 배운 내용으로 고친다면?
struct User {
    active: bool,
    username: &str,
    email: &str,
}

fn main() {
    let user1 = User {
        active: true,
        username: "someusername123",
        email: "someone@example.com",
    };

    println!("{} {} {}", user1.active, user1.username, user1.email);
}
