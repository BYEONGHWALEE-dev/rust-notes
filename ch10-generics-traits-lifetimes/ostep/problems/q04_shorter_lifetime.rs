// 문제 q04 — 유형: 컴파일될까? | 난이도: ★★☆ | Rust 10.3 라이프타임 / OSTEP 7.5 STCF(남은 시간이 짧은 작업 고르기)
// 질문:
//   (1) 이 코드는 컴파일될까? 안 된다면 어느 줄에서 어떤 에러(E번호)인가?
//   (2) 컴파일러 제안대로 shorter에 <'a>를 붙이면 이번에는 어느 줄에서 어떤 에러가 나나?
//   (3) "고른 작업"을 블록 밖에서 쓰고 싶다면 어떻게 고치나? (방법 두 가지)
// 확인: rustc --edition 2021 q04_shorter_lifetime.rs

struct Job {
    name: String,
    remaining: u32,
}

fn shorter(a: &Job, b: &Job) -> &Job {
    if a.remaining <= b.remaining {
        a
    } else {
        b
    }
}

fn main() {
    let a = Job { name: String::from("A"), remaining: 90 };
    let pick;
    {
        let b = Job { name: String::from("B"), remaining: 10 };
        pick = shorter(&a, &b);
    }
    println!("next: {}", pick.name);
}
