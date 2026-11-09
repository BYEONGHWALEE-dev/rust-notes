// 문제 q06 — 유형: 고쳐 보세요 | 난이도: ★★☆ | OSTEP 4.5 Data Structures (process list, xv6 allocproc)
// 질문: allocproc은 빈 칸이 없으면 None을 돌려준다. main이 컴파일되지 않는다. 에러를 예측하고,
//       match(또는 if let)로 고쳐서 아래처럼 출력되게 하라.
//         pid 1 -> slot 0
//         pid 2 -> slot 1
//         pid 3: proc table full
//       C의 xv6 allocproc은 실패 시 0(NULL)을 돌려준다. 호출자가 검사를 빼먹으면 어떻게 되나?
#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Unused,
    Embryo,
    Runnable,
}

#[derive(Debug, Clone, Copy)]
struct Proc {
    pid: u32,
    state: State,
}

fn allocproc(table: &mut [Proc; 2], pid: u32) -> Option<usize> {
    for i in 0..table.len() {
        if table[i].state == State::Unused {
            table[i] = Proc { pid, state: State::Embryo };
            return Some(i);
        }
    }
    None
}

fn main() {
    let mut table = [Proc { pid: 0, state: State::Unused }; 2];
    for pid in 1..=3 {
        let i = allocproc(&mut table, pid);
        table[i].state = State::Runnable;
        println!("pid {pid} -> slot {i}");
    }
}
