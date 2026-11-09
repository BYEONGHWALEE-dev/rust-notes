// 문제 q02 — 유형: 컴파일될까? | 난이도: ★☆☆ | Rust 10.2 트레이트 바운드 / OSTEP 7장 정책 교체
// 질문:
//   (1) 이 코드는 컴파일될까? 안 된다면 어느 줄에서 어떤 에러(E번호)이고, 컴파일러는 무엇을 제안하나?
//   (2) (1)을 고친 뒤 main에 `run_once(&mut 42u32, &[1]);`을 추가하면 어떤 에러가 나나?
//   (3) C로 "정책을 갈아 끼울 수 있는 스케줄러"를 짠다면 보통 무엇을 넘기나? 그 방식에서 (2) 같은 실수는 언제 드러나나?
// 확인: rustc --edition 2021 q02_missing_bound.rs

trait Scheduler {
    fn pick_next(&mut self, ready: &[u32]) -> Option<usize>;
}

struct Fifo;

impl Scheduler for Fifo {
    fn pick_next(&mut self, ready: &[u32]) -> Option<usize> {
        if ready.is_empty() {
            None
        } else {
            Some(0)
        }
    }
}

fn run_once<S>(sched: &mut S, ready: &[u32]) -> Option<usize> {
    sched.pick_next(ready)
}

fn main() {
    let mut f = Fifo;
    println!("{:?}", run_once(&mut f, &[5, 3]));
}
