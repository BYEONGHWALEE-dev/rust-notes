// OSTEP 4.3 Process Creation: A Little More Detail (그림 4.1 Loading: From Program To Process)
// 디스크의 프로그램 → 주소 공간에 code·static data 적재 → 스택(argc/argv)·힙·fd 0/1/2 준비 → PC를 main으로.
// 각 단계를 struct와 메서드로 따라간다. 주소는 실제 OS가 아니라 이 예제가 정한 가상의 값이다.
// 실행: cargo run

const PAGE: usize = 4096;

/// 디스크 위의 실행 파일 (아직 프로세스가 아니다: "lifeless thing")
struct Program {
    name: String,
    code_size: usize,
    data_size: usize,
    entry: usize, // code 시작에서 main까지의 오프셋
}

/// 주소 공간의 한 구역 [start, start + size)
#[derive(Debug, Clone, Copy)]
struct Region {
    start: usize,
    size: usize,
}

impl Region {
    fn end(&self) -> usize {
        self.start + self.size
    }

    fn contains(&self, addr: usize) -> bool {
        addr >= self.start && addr < self.end()
    }
}

#[derive(Debug, Clone, Copy)]
struct AddressSpace {
    code: Region,
    data: Region,
    heap: Region,
    stack: Region,
    total: usize,
}

impl AddressSpace {
    fn region_of(&self, addr: usize) -> &'static str {
        if self.code.contains(addr) {
            "code"
        } else if self.data.contains(addr) {
            "static data"
        } else if self.heap.contains(addr) {
            "heap"
        } else if self.stack.contains(addr) {
            "stack"
        } else {
            "unmapped (heap과 stack 사이 빈 공간)"
        }
    }

    fn print(&self) {
        println!("  {:<12} {:>8} .. {:>8}", "region", "start", "end");
        println!("  {:<12} {:>#8x} .. {:>#8x}", "code", self.code.start, self.code.end());
        println!("  {:<12} {:>#8x} .. {:>#8x}", "static data", self.data.start, self.data.end());
        println!("  {:<12} {:>#8x} .. {:>#8x}", "heap", self.heap.start, self.heap.end());
        println!("  {:<12} {:>#8x} .. {:>#8x}", "stack", self.stack.start, self.stack.end());
    }
}

/// 4.1 machine state 중 레지스터 (PC와 SP만)
#[derive(Debug, Clone, Copy)]
struct Registers {
    pc: usize,
    sp: usize,
}

#[derive(Debug, Clone, Copy)]
struct Process {
    pid: u32,
    aspace: AddressSpace,
    regs: Registers,
    fds: [bool; 3],
    argc: usize,
}

fn load(pid: u32, prog: &Program, args: &[&str], total: usize) -> Process {
    println!("[1] {}: code {}B, static data {}B를 주소 공간 아래쪽에 올린다", prog.name, prog.code_size, prog.data_size);
    let code = Region { start: 0, size: prog.code_size };
    let data = Region { start: code.end(), size: prog.data_size };

    println!("[2] 스택을 주소 공간 꼭대기에 한 페이지 잡고 argc={}를 넣는다", args.len());
    let stack = Region { start: total - PAGE, size: PAGE };

    println!("[3] 힙을 data 바로 뒤에 작게(한 페이지) 잡는다. malloc이 부족하면 나중에 늘린다");
    let heap = Region { start: data.end(), size: PAGE };

    println!("[4] fd 0, 1, 2 (stdin, stdout, stderr)를 연다");
    let fds = [true; 3];

    println!("[5] PC = main 주소, SP = 스택 꼭대기. 이제 main으로 점프");
    let regs = Registers {
        pc: code.start + prog.entry,
        sp: stack.end(),
    };

    Process {
        pid,
        aspace: AddressSpace { code, data, heap, stack, total },
        regs,
        fds,
        argc: args.len(),
    }
}

/// fork 미리 보기(OSTEP 5장): 부모 PCB를 통째로 복사하고 pid만 바꾼다.
/// 나머지 필드가 전부 Copy라서 `..*parent`로 참조 너머의 값을 복사할 수 있다.
fn fork(parent: &Process, child_pid: u32) -> Process {
    Process {
        pid: child_pid,
        ..*parent
    }
}

fn main() {
    let prog = Program {
        name: String::from("hello"),
        code_size: 0x1800,
        data_size: 0x400,
        entry: 0x120,
    };

    let p = load(10, &prog, &["hello", "-v"], 0x10000);
    println!();
    println!("pid {} 주소 공간 (총 {:#x}B):", p.pid, p.aspace.total);
    p.aspace.print();
    println!("PC = {:#x}, SP = {:#x}, argc = {}, fd 열림 = {:?}", p.regs.pc, p.regs.sp, p.argc, p.fds);

    println!();
    let probes = [p.regs.pc, p.regs.sp - 4, p.aspace.heap.start + 10, 0x8000];
    for addr in probes {
        println!("  {:#7x} -> {}", addr, p.aspace.region_of(addr));
    }

    let c = fork(&p, 11);
    println!();
    println!("fork: pid {} -> pid {}, 자식 PC = {:#x} (부모와 같다)", p.pid, c.pid, c.regs.pc);
}
