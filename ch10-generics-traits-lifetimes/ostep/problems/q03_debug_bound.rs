// 문제 q03 — 유형: 컴파일될까? | 난이도: ★☆☆ | Rust 10.2 트레이트 바운드(+로 여러 개) / OSTEP 7.7 RR 설정 기록
// 질문: 스케줄러 설정을 로그로 남기는 함수다.
//   (1) 이 코드는 컴파일될까? 안 된다면 어느 줄에서 어떤 에러(E번호)인가?
//   (2) 고친 뒤 출력은?
// 확인: rustc --edition 2021 q03_debug_bound.rs && ./q03_debug_bound
use std::fmt::Debug;

trait Scheduler {
    fn name(&self) -> String;
}

struct RoundRobin {
    quantum: u32,
}

impl Scheduler for RoundRobin {
    fn name(&self) -> String {
        format!("RR(q={})", self.quantum)
    }
}

fn log_config<S: Scheduler + Debug>(s: &S) {
    println!("{} = {:?}", s.name(), s);
}

fn main() {
    log_config(&RoundRobin { quantum: 10 });
}
