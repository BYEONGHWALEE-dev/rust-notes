// OSTEP 4.5 Data Structures: xv6 proc_state 여섯 가지(그림 4.5)와 process list.
// C enum은 이름 붙은 정수일 뿐이지만, Rust enum은 variant마다 데이터를 담을 수 있다:
//   Sleeping 은 어떤 채널(chan)에서 자는지, Zombie 는 종료 코드를 함께 들고 있다.
// C에서는 이 정보가 struct proc의 별도 필드(chan, xstate)라서 "상태와 맞지 않는 값"이 남을 수 있다.
// 실행: cargo run

#[derive(Debug, Clone, Copy, PartialEq)]
enum ProcState {
    Unused,
    Embryo,
    Sleeping { chan: usize },
    Runnable,
    Running,
    Zombie { exit_code: i32 },
}

#[derive(Debug, Clone, Copy)]
struct Proc {
    pid: u32,
    parent: u32,
    state: ProcState,
}

const NPROC: usize = 4;
const DISK_CHAN: usize = 0xd15c;

/// xv6 allocproc: Unused 칸을 찾아 Embryo로 만든다. 꽉 차면 None.
fn allocproc(table: &mut [Proc; NPROC], next_pid: &mut u32, parent: u32) -> Option<usize> {
    for i in 0..NPROC {
        if table[i].state == ProcState::Unused {
            table[i] = Proc {
                pid: *next_pid,
                parent,
                state: ProcState::Embryo,
            };
            *next_pid += 1;
            return Some(i);
        }
    }
    None
}

/// 같은 chan에서 자는 프로세스를 모두 Runnable로. 깨운 개수를 돌려준다.
fn wakeup(table: &mut [Proc; NPROC], chan: usize) -> usize {
    let mut n = 0;
    for i in 0..NPROC {
        if let ProcState::Sleeping { chan: c } = table[i].state {
            if c == chan {
                table[i].state = ProcState::Runnable;
                n += 1;
            }
        }
    }
    n
}

/// 부모가 자식 좀비 하나를 거둔다(reap): 종료 코드를 받고 칸을 Unused로 돌려놓는다.
fn wait(table: &mut [Proc; NPROC], parent: u32) -> Option<(u32, i32)> {
    for i in 0..NPROC {
        if table[i].parent != parent {
            continue;
        }
        if let ProcState::Zombie { exit_code } = table[i].state {
            let pid = table[i].pid;
            table[i].state = ProcState::Unused;
            return Some((pid, exit_code));
        }
    }
    None
}

fn describe(s: ProcState) -> String {
    match s {
        ProcState::Unused => String::from("UNUSED"),
        ProcState::Embryo => String::from("EMBRYO"),
        ProcState::Sleeping { chan } => format!("SLEEPING(chan={chan:#x})"),
        ProcState::Runnable => String::from("RUNNABLE"),
        ProcState::Running => String::from("RUNNING"),
        ProcState::Zombie { exit_code } => format!("ZOMBIE(exit={exit_code})"),
    }
}

fn dump(title: &str, table: &[Proc; NPROC]) {
    println!("-- {title}");
    for i in 0..NPROC {
        let p = table[i];
        match p.state {
            ProcState::Unused => println!("  [{i}] (빈 칸)"),
            _ => println!("  [{i}] pid={} parent={} {}", p.pid, p.parent, describe(p.state)),
        }
    }
}

fn must(slot: Option<usize>) -> usize {
    match slot {
        Some(i) => i,
        None => panic!("proc table full"),
    }
}

fn main() {
    let empty = Proc {
        pid: 0,
        parent: 0,
        state: ProcState::Unused,
    };
    let mut table = [empty; NPROC];
    let mut next_pid = 1;

    let init = must(allocproc(&mut table, &mut next_pid, 0));
    table[init].state = ProcState::Running;
    let init_pid = table[init].pid;

    let sh = must(allocproc(&mut table, &mut next_pid, init_pid));
    let cat = must(allocproc(&mut table, &mut next_pid, init_pid));
    table[sh].state = ProcState::Sleeping { chan: DISK_CHAN }; // 디스크 읽기를 기다리며 잔다
    table[cat].state = ProcState::Runnable;
    dump("sh는 디스크 대기, cat은 실행 대기", &table);

    let last = must(allocproc(&mut table, &mut next_pid, init_pid));
    table[last].state = ProcState::Runnable;
    match allocproc(&mut table, &mut next_pid, init_pid) {
        Some(i) => println!("칸 {i}에 할당"),
        None => println!("allocproc: 빈 칸 없음 (NPROC = {NPROC})"),
    }

    let woken = wakeup(&mut table, DISK_CHAN);
    println!("디스크 인터럽트: {woken}개 깨움");

    table[cat].state = ProcState::Zombie { exit_code: 0 };
    dump("cat 종료 (아직 거두지 않음)", &table);

    for _ in 0..2 {
        match wait(&mut table, init_pid) {
            Some((pid, code)) => println!("wait: pid {pid} 거둠, exit code {code}"),
            None => println!("wait: 거둘 좀비 없음"),
        }
    }

    let reused = must(allocproc(&mut table, &mut next_pid, init_pid));
    dump(&format!("새 프로세스가 칸 {reused} 재사용"), &table);
}
