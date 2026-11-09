// 문제 q05 — 유형: 컴파일될까?(C 대응) | 난이도: ★★☆ | OSTEP 4.5 그림 4.5 (struct proc *parent)
// 질문: xv6의 `struct proc *parent;`를 그대로 Rust 참조로 옮겼다. 컴파일될까? 안 된다면 몇 번째 줄에서 어떤 에러가?
//       에러를 "고친다" 해도 PCB 안에 부모 참조를 두는 설계가 Rust에서 왜 불편한지 두 가지 이유를 생각해 보라.
//       (힌트: 첫 프로세스 init의 부모는? 부모가 먼저 exit하면?)
struct Proc {
    pid: u32,
    parent: &Proc,
}

fn main() {
    println!("pcb");
}
