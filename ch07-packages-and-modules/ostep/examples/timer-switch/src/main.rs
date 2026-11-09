// OSTEP 6.3 Switching Between Processes, 그림 6.3 (timer interrupt로 A -> B 전환)
// 레지스터 저장이 두 번 일어나는 것을 출력으로 본다:
//   1) timer interrupt: 하드웨어가 user 레지스터를 그 프로세스의 kernel stack에 저장 (hw::Cpu::interrupt)
//   2) switch():        OS가 kernel 레지스터를 PCB(proc.context)에 저장하고 다음 프로세스 것을 복원 (kernel::swtch)
// 모듈: hw(하드웨어)와 kernel(OS)을 인라인 모듈로 나눴다. kernel::swtch는 private이라 main에서 부를 수 없다.
// 실행: cargo run

mod hw {
    pub const TRAP_HANDLER: u32 = 0x8000_0100;

    #[derive(Debug, Clone, Copy)]
    pub struct Regs {
        pub pc: u32,
        pub sp: u32,
    }

    pub struct Cpu {
        pub user: Regs,   // 지금 CPU에 올라 있는 user-mode 레지스터
        pub kernel: Regs, // 지금 CPU에 올라 있는 kernel-mode 레지스터
        kernel_mode: bool,
    }

    impl Cpu {
        pub fn new() -> Cpu {
            Cpu {
                user: Regs { pc: 0, sp: 0 },
                kernel: Regs { pc: 0, sp: 0 },
                kernel_mode: true,
            }
        }

        pub fn mode(&self) -> &'static str {
            if self.kernel_mode {
                "kernel"
            } else {
                "user"
            }
        }

        /// user mode에서 명령 하나 실행
        pub fn step_user(&mut self) {
            self.user.pc += 4;
        }

        /// timer interrupt: user regs -> k-stack, kernel mode로, trap handler로 점프
        pub fn interrupt(&mut self, kstack: &mut Regs) {
            *kstack = self.user;
            self.kernel_mode = true;
            self.kernel.pc = TRAP_HANDLER;
        }

        /// return-from-trap: k-stack -> user regs, user mode로
        pub fn return_from_trap(&mut self, kstack: &Regs) {
            self.user = *kstack;
            self.kernel_mode = false;
        }
    }

    pub struct Timer {
        interval: u32,
        left: u32,
    }

    impl Timer {
        /// boot 때 OS가 시작시키는 timer (특권 연산)
        pub fn start(interval: u32) -> Timer {
            Timer {
                interval,
                left: interval,
            }
        }

        /// 한 칸 지나감. interrupt를 일으킬 때가 되면 true
        pub fn tick(&mut self) -> bool {
            self.left -= 1;
            if self.left == 0 {
                self.left = self.interval;
                true
            } else {
                false
            }
        }
    }
}

mod kernel {
    use crate::hw::{Cpu, Regs};

    pub struct Proc {
        pub name: &'static str,
        pub kstack: Regs,  // trap 때 하드웨어가 저장한 user regs (trapframe)
        pub context: Regs, // switch() 때 OS가 저장한 kernel regs (그림 4.5 struct context)
    }

    impl Proc {
        pub fn new(name: &'static str, entry: u32, kstack_top: u32) -> Proc {
            Proc {
                name,
                kstack: Regs {
                    pc: entry,
                    sp: 0x7fff_fff0,
                },
                context: Regs {
                    pc: crate::hw::TRAP_HANDLER,
                    sp: kstack_top,
                },
            }
        }
    }

    /// 그림 6.4 swtch 흉내: 지금 kernel regs를 돌려주고(호출자가 old PCB에 저장) new를 CPU에 올린다.
    /// sp가 바뀌는 순간이 "k-stack 전환"이다. private: kernel 밖에서는 부를 수 없다.
    fn swtch(cpu: &mut Cpu, new: Regs) -> Regs {
        let old = cpu.kernel;
        cpu.kernel = new;
        old
    }

    /// timer interrupt handler. round robin으로 다음 프로세스를 고르고 전환한다. 새 current를 돌려준다.
    pub fn timer_handler(cpu: &mut Cpu, procs: &mut [Proc], current: usize) -> usize {
        let next = (current + 1) % procs.len();
        println!(
            "      [os] Handle the trap ({} mode): switch {} -> {}",
            cpu.mode(),
            procs[current].name,
            procs[next].name
        );
        procs[current].context = swtch(cpu, procs[next].context);
        println!(
            "      [os] save kregs({}) -> proc({}).context, restore kregs({}), k-stack sp = {:#x}",
            procs[current].name,
            procs[current].name,
            procs[next].name,
            cpu.kernel.sp
        );
        cpu.return_from_trap(&procs[next].kstack);
        println!(
            "      [hw] return-from-trap: restore regs({}) from k-stack({}), jump pc = {:#x} ({} mode)",
            procs[next].name,
            procs[next].name,
            cpu.user.pc,
            cpu.mode()
        );
        next
    }
}

fn main() {
    let mut cpu = hw::Cpu::new();
    let mut procs = [
        kernel::Proc::new("A", 0x1000, 0x8000_a000),
        kernel::Proc::new("B", 0x2000, 0x8000_b000),
    ];

    println!("[os@boot] trap table에 timer handler 등록, timer 시작 (3칸마다 interrupt)");
    let mut timer = hw::Timer::start(3);

    let mut current = 0;
    cpu.kernel = procs[current].context;
    cpu.return_from_trap(&procs[current].kstack);
    println!("[os] A부터 실행 (return-from-trap, {} mode)", cpu.mode());

    for t in 1..=10 {
        if timer.tick() {
            println!("t={t:>2} timer interrupt!");
            cpu.interrupt(&mut procs[current].kstack);
            println!(
                "      [hw] save regs({}) pc = {:#x} -> k-stack({}), jump trap handler",
                procs[current].name,
                procs[current].kstack.pc,
                procs[current].name
            );
            current = kernel::timer_handler(&mut cpu, &mut procs, current);
        } else {
            cpu.step_user();
            println!("t={t:>2} [{}] user pc = {:#x}", procs[current].name, cpu.user.pc);
        }
    }
    // kernel::swtch(&mut cpu, procs[0].context); // E0603 function `swtch` is private
}
