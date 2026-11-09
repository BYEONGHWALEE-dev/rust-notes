// 하드웨어 흉내. kernel의 private 자식 모듈이라 여기의 `pub`은 사실상 "kernel 트리 안에서만 공개"다.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    User,
    Kernel,
}

pub struct Cpu {
    mode: Mode,                // hw 모듈 밖(kernel 포함)에서는 직접 못 바꾼다. trap/return-from-trap으로만 바뀐다
    trap_table: Option<usize>, // boot 때 OS가 알려 준 trap handler 주소
}

impl Cpu {
    /// 전원을 켜면 kernel mode (그림 6.2: boot는 kernel mode에서 일어난다)
    pub fn power_on() -> Cpu {
        Cpu {
            mode: Mode::Kernel,
            trap_table: None,
        }
    }

    /// trap table 위치 설정. 특권 명령이라 kernel mode에서만 허용.
    pub fn set_trap_table(&mut self, addr: usize) {
        self.assert_kernel_mode("set_trap_table");
        self.trap_table = Some(addr);
    }

    /// trap 명령: 레지스터를 kernel stack에 저장, kernel mode로, trap table이 가리키는 handler로 점프
    pub fn trap(&mut self) {
        match self.trap_table {
            Some(addr) => println!("  [hw] trap: regs -> k-stack, User -> Kernel, jump {addr:#x}"),
            None => panic!("trap table이 없다: boot가 안 됐다"),
        }
        self.mode = Mode::Kernel;
    }

    /// return-from-trap: kernel stack에서 레지스터 복원, user mode로
    pub fn return_from_trap(&mut self) {
        println!("  [hw] return-from-trap: k-stack -> regs, Kernel -> User");
        self.mode = Mode::User;
    }

    /// 실제 CPU라면 user mode에서 특권 명령을 실행하는 순간 예외가 나고 OS가 프로세스를 죽인다.
    pub fn assert_kernel_mode(&self, what: &str) {
        if self.mode != Mode::Kernel {
            panic!("{what}: user mode에서 특권 연산 시도 -> 프로세스 종료");
        }
    }
}
