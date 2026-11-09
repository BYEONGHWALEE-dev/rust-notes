// OSTEP 4.5 그림 4.5 (xv6 struct context, struct proc = PCB)를 Rust struct로 옮긴다.
// 상태(state)는 일부러 C처럼 정수 상수로 둔다. 6장(ch06 ostep)에서 enum으로 바꾸며 차이를 느껴 본다.
// 실행: cargo run

// 그림 4.5의 필드를 빠짐없이 옮겨 두느라, 이 예제에서 읽지 않는 필드가 있다.
#![allow(dead_code)]

const NOFILE: usize = 4; // xv6는 16. 출력을 짧게 하려고 줄였다

// C의 enum proc_state { UNUSED, EMBRYO, SLEEPING, RUNNABLE, RUNNING, ZOMBIE }를 흉내 낸 정수
const UNUSED: u8 = 0;
const EMBRYO: u8 = 1;
const SLEEPING: u8 = 2;
const RUNNABLE: u8 = 3;
const RUNNING: u8 = 4;
const ZOMBIE: u8 = 5;

/// 멈춘 프로세스를 다시 돌리려고 저장해 두는 레지스터 (그림 4.5 struct context, 32비트 x86)
#[derive(Debug, Clone, Copy)]
struct Context {
    eip: u32, // PC(program counter): 다음에 실행할 명령 주소
    esp: u32, // stack pointer
    ebx: u32,
    ecx: u32,
    edx: u32,
    esi: u32,
    edi: u32,
    ebp: u32, // frame pointer
}

impl Context {
    fn zeroed() -> Context {
        Context {
            eip: 0,
            esp: 0,
            ebx: 0,
            ecx: 0,
            edx: 0,
            esi: 0,
            edi: 0,
            ebp: 0,
        }
    }
}

/// 프로세스 ID. u32를 튜플 구조체로 감싸서 크기(sz)·주소 같은 다른 정수와 섞어 쓰는 실수를 타입으로 막는다.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pid(u32);

/// 그림 4.5 struct proc. chan, cwd, tf(trapframe)는 뒤 장에서 다룰 개념이라 뺐다.
#[derive(Debug)]
struct Proc {
    name: String,
    mem: usize,    // 프로세스 메모리 시작 주소 (C: char *mem)
    sz: usize,     // 프로세스 메모리 크기
    kstack: usize, // 커널 스택 바닥 주소 (C: char *kstack)
    state: u8,
    pid: Pid,
    parent: Pid, // C는 struct proc *parent. 여기서는 포인터 대신 pid로 가리킨다 (problems/q05 참고)
    killed: bool,
    ofile: [bool; NOFILE], // 열린 파일 (C: struct file *ofile[NOFILE])
    context: Context,
}

impl Proc {
    /// xv6 allocproc 흉내: 새 PCB는 EMBRYO(생성 중) 상태로 시작한다.
    fn new(name: &str, pid: Pid, parent: Pid) -> Proc {
        Proc {
            name: String::from(name),
            mem: 0,
            sz: 0,
            kstack: 0,
            state: EMBRYO,
            pid,
            parent,
            killed: false,
            ofile: [true, true, true, false], // 4.3: stdin, stdout, stderr는 기본으로 열려 있다
            context: Context::zeroed(),
        }
    }

    fn open_files(&self) -> usize {
        let mut n = 0;
        for open in self.ofile {
            if open {
                n += 1;
            }
        }
        n
    }

    /// 컨텍스트 스위치의 앞 절반: CPU 레지스터를 PCB에 저장
    fn save_context(&mut self, regs: Context) {
        self.context = regs;
    }

    /// 컨텍스트 스위치의 뒤 절반: PCB에서 레지스터를 꺼낸다. Context가 Copy라서 값이 복사된다.
    fn restore_context(&self) -> Context {
        self.context
    }

    fn state_name(&self) -> &'static str {
        if self.state == UNUSED {
            "UNUSED"
        } else if self.state == EMBRYO {
            "EMBRYO"
        } else if self.state == SLEEPING {
            "SLEEPING"
        } else if self.state == RUNNABLE {
            "RUNNABLE"
        } else if self.state == RUNNING {
            "RUNNING"
        } else if self.state == ZOMBIE {
            "ZOMBIE"
        } else {
            "???" // 정수라서 이런 값이 들어올 수 있다. enum이면 이 가지가 필요 없다
        }
    }
}

fn main() {
    let mut init = Proc::new("init", Pid(1), Pid(0));
    init.sz = 4096 * 4;
    init.kstack = 0x8010_0000;
    // 4.3: PC는 진입점, SP는 스택 꼭대기. 나머지 레지스터는 struct update 문법으로 0
    init.context = Context {
        eip: 0x1000,
        esp: init.sz as u32,
        ..Context::zeroed()
    };
    init.state = RUNNABLE;

    let mut sh = Proc::new("sh", Pid(2), init.pid);
    sh.sz = 4096 * 2;
    sh.context = Context {
        eip: 0x1000,
        esp: sh.sz as u32,
        ..Context::zeroed()
    };
    sh.state = RUNNABLE;

    println!("{:#?}", sh);
    println!(
        "sh: state={} 열린 fd {}개, 부모가 init인가? {}",
        sh.state_name(),
        sh.open_files(),
        sh.parent == init.pid
    );

    // init이 돌다가 멈춘다고 가정: 그 순간의 CPU 레지스터
    init.state = RUNNING;
    let cpu = Context {
        eip: 0x1010,
        esp: 0x3ff0,
        ebx: 7,
        ..Context::zeroed()
    };
    init.save_context(cpu);
    init.state = RUNNABLE;

    let cpu = sh.restore_context();
    sh.state = RUNNING;
    println!(
        "switch: {}(eip={:#x}, {}) -> {}(eip={:#x}, {})",
        init.name,
        init.context.eip,
        init.state_name(),
        sh.name,
        cpu.eip,
        sh.state_name()
    );

    sh.state = 42; // 컴파일된다. C의 enum처럼 아무 정수나 들어간다
    println!("잘못된 상태: {}", sh.state_name());
}
