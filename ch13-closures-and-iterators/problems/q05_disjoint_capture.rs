// 문제 q05 — 유형: 컴파일될까? | 난이도: ★★★ | 관련 절: 13.1 클로저: 자신의 환경을 캡처하는 익명 함수
// 실행: rustc --edition 2021 q05_disjoint_capture.rs && ./q05_disjoint_capture
// 질문: (1) edition 2021로 컴파일하면 컴파일되는가? 된다면 출력은?
//       (2) 같은 파일을 `rustc --edition 2018`로 컴파일하면 결과가 달라지는가? 이유는?

struct Player {
    name: String,
    score: u32,
}

fn main() {
    let mut p = Player {
        name: String::from("ferris"),
        score: 0,
    };

    let mut add = |n: u32| p.score += n;

    println!("{}", p.name);
    add(10);
    add(5);

    println!("{} {}", p.name, p.score);
}
