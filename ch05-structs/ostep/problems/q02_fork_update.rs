// 문제 q02 — 유형: 컴파일될까? | 난이도: ★★☆ | OSTEP 4.2 Process API(Create), 4.5 PCB (fork는 OSTEP 5장 미리 보기)
// 질문: 부모 PCB를 바탕으로 struct update 문법(..)으로 자식 PCB를 만든다.
//       (1) 컴파일될까? 안 된다면 몇 번째 줄이 왜?
//       (2) 에러 나는 줄만 지우면 컴파일되나? 그때 15번째 줄은 왜 괜찮은가?
#[derive(Debug)]
struct Proc {
    pid: u32,
    name: String,
    sz: usize,
}

fn main() {
    let parent = Proc { pid: 1, name: String::from("sh"), sz: 4096 };
    let child = Proc { pid: 2, ..parent };
    println!("{} {}", parent.pid, parent.sz);
    println!("{:?}", parent);
    println!("{:?}", child);
}
