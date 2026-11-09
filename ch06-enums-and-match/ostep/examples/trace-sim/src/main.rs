// OSTEP 4.4 그림 4.3(CPU만)·그림 4.4(CPU와 I/O) 트레이스를 재현하는 작은 시뮬레이터.
// process-run.py(Homework)를 단순화한 것: I/O 명령은 실행 칸 1개를 쓰고, 그 뒤 IO_TICKS 칸 동안 Blocked.
// process-run.py와 달리 io_done 명령 칸이 없고, I/O 길이 기본값도 다르다(그쪽은 5).
// 규칙(한 칸마다):
//   (a) I/O가 끝난 프로세스를 Ready로 (Fig 4.4처럼 바로 Running이 되지 않는다)
//   (b) Running이 없으면 Ready 중 번호가 가장 작은 것을 Running으로 (I/O를 시작하면 다른 프로세스로 전환)
//   (c) 이 칸의 상태를 기록
//   (d) Blocked 프로세스의 남은 I/O 시간을 1 줄임
//   (e) Running 프로세스가 명령 하나를 실행
// 실행: cargo run

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Ready,
    Running,
    Blocked,
    Done,
}

#[derive(Debug, Clone, Copy)]
enum Instr {
    Cpu,
    Io,
}

const IO_TICKS: u32 = 3;

struct Proc {
    name: String,
    prog: Vec<Instr>,
    pc: usize,
    state: State,
    io_left: u32,
}

impl Proc {
    fn new(name: &str, prog: Vec<Instr>) -> Proc {
        Proc {
            name: String::from(name),
            prog,
            pc: 0,
            state: State::Ready,
            io_left: 0,
        }
    }

    fn label(&self) -> &'static str {
        match self.state {
            State::Ready => "Ready",
            State::Running => "Running",
            State::Blocked => "Blocked",
            State::Done => "-",
        }
    }
}

fn add_note(notes: &mut String, text: &str) {
    if !notes.is_empty() {
        notes.push_str(", ");
    }
    notes.push_str(text);
}

fn all_done(procs: &[Proc]) -> bool {
    for p in procs {
        if p.state != State::Done {
            return false;
        }
    }
    true
}

fn run(title: &str, procs: &mut [Proc]) {
    println!("== {title}");
    print!("{:>4}", "Time");
    for p in procs.iter() {
        print!(" {:>8}", p.name);
    }
    println!("  Notes");

    let mut t = 0;
    let mut cpu_busy = 0;
    while !all_done(procs) {
        t += 1;
        let mut notes = String::new();

        // (a) I/O 완료
        for i in 0..procs.len() {
            if procs[i].state == State::Blocked && procs[i].io_left == 0 {
                procs[i].state = if procs[i].pc == procs[i].prog.len() {
                    State::Done
                } else {
                    State::Ready
                };
                add_note(&mut notes, &format!("{} I/O done", procs[i].name));
            }
        }

        // (b) 스케줄
        let mut running: Option<usize> = None;
        for i in 0..procs.len() {
            if procs[i].state == State::Running {
                running = Some(i);
            }
        }
        if running.is_none() {
            for i in 0..procs.len() {
                if procs[i].state == State::Ready {
                    procs[i].state = State::Running;
                    running = Some(i);
                    break;
                }
            }
        }

        // (c) 기록
        let mut labels: Vec<&'static str> = Vec::new();
        for p in procs.iter() {
            labels.push(p.label());
        }

        // (d) 진행 중인 I/O
        for i in 0..procs.len() {
            if procs[i].state == State::Blocked && procs[i].io_left > 0 {
                procs[i].io_left -= 1;
            }
        }

        // (e) 실행
        if let Some(i) = running {
            cpu_busy += 1;
            let instr = procs[i].prog[procs[i].pc];
            procs[i].pc += 1;
            match instr {
                Instr::Cpu => {}
                Instr::Io => {
                    procs[i].state = State::Blocked;
                    procs[i].io_left = IO_TICKS;
                    add_note(&mut notes, &format!("{} initiates I/O", procs[i].name));
                }
            }
            if procs[i].state == State::Running && procs[i].pc == procs[i].prog.len() {
                procs[i].state = State::Done;
                add_note(&mut notes, &format!("{} now done", procs[i].name));
            }
        }

        print!("{:>4}", t);
        for l in labels {
            print!(" {:>8}", l);
        }
        println!("  {notes}");
    }
    println!("CPU 사용률: {cpu_busy}/{t} = {}%", cpu_busy * 100 / t);
    println!();
}

fn main() {
    use Instr::{Cpu, Io};

    let mut fig43 = vec![Proc::new("P0", vec![Cpu; 4]), Proc::new("P1", vec![Cpu; 4])];
    run("그림 4.3: CPU만", &mut fig43);

    let mut fig44 = vec![
        Proc::new("P0", vec![Cpu, Cpu, Io, Cpu, Cpu]),
        Proc::new("P1", vec![Cpu; 5]),
    ];
    run("그림 4.4: CPU와 I/O", &mut fig44);

    let mut alone = vec![Proc::new("P0", vec![Cpu, Cpu, Io, Cpu, Cpu])];
    run("비교: P0 혼자 (I/O 동안 CPU가 논다)", &mut alone);
}
