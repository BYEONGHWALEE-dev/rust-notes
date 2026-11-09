// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | OSTEP 4.5 Data Structures (PCB의 state 갱신)
// 질문: 컴파일될까? 안 된다면 몇 번째 줄에서 어떤 에러가 나는가?
//       C에서는 `struct proc p = {1, EMBRYO}; p.state = RUNNABLE;`이 그냥 된다. Rust는 무엇이 다른가?
struct Proc {
    pid: u32,
    state: &'static str,
}

fn main() {
    let p = Proc { pid: 1, state: "EMBRYO" };
    p.state = "RUNNABLE";
    println!("{} {}", p.pid, p.state);
}
