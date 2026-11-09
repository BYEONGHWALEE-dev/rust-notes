// kernel 모듈. 여기의 private 항목은 kernel과 그 자식 모듈(hw, trap)만 쓸 수 있다.
mod hw; // private: user 쪽에서는 `crate::kernel::hw`라는 경로를 쓰는 순간 E0603
mod trap;

/// system call 번호 (xv6 syscall.h에 해당). 사용자 프로그램이 알아야 하는 계약이라 pub.
pub mod nr {
    pub const WRITE: usize = 1;
    pub const GETPID: usize = 2;
    pub const READ_DISK: usize = 3;
    pub const EXIT: usize = 4;
}

/// 기계 전체. 타입 이름은 pub이지만 필드는 전부 private:
/// 사용자 코드는 Machine을 직접 만들 수도(boot()로만), CPU mode나 디스크를 직접 만질 수도 없다.
pub struct Machine {
    cpu: hw::Cpu,
    disk: [u8; 8],
    pid: u32,
    exit_code: Option<i32>,
}

/// 그림 6.2 "OS @ boot": kernel mode로 켜지고, trap table을 하드웨어에 알려 준다.
pub fn boot() -> Machine {
    let mut cpu = hw::Cpu::power_on();
    println!("[os@boot] trap table 초기화 (특권 명령)");
    cpu.set_trap_table(trap::TRAP_TABLE_ADDR);
    Machine {
        cpu,
        disk: [7, 1, 4, 2, 8, 5, 7, 0],
        pid: 0,
        exit_code: None,
    }
}

impl Machine {
    /// 그림 6.2 "OS @ run": process list 등록, 메모리·스택 준비 후 return-from-trap으로 user mode 진입
    pub fn start_process(&mut self, name: &str) {
        self.pid += 1;
        println!(
            "[os] {name}: process list에 추가(pid {}), 메모리 할당, 적재, argv 스택 준비",
            self.pid
        );
        self.cpu.return_from_trap();
    }

    /// 사용자 코드가 커널에 들어오는 유일한 문(trap 명령 흉내).
    /// 어디로 점프할지는 호출자가 아니라 boot 때 등록한 trap table이 정한다.
    pub fn syscall(&mut self, num: usize, arg: i64) -> i64 {
        self.cpu.trap();
        let ret = trap::dispatch(self, num, arg);
        self.cpu.return_from_trap();
        ret
    }

    /// exit 이후 커널의 정리. 실제 exit()은 user로 돌아오지 않지만 여기서는 단순화했다.
    pub fn finish(&mut self) -> i32 {
        let code = match self.exit_code {
            Some(c) => c,
            None => {
                println!("[os] exit 없이 끝남: 강제 종료로 처리");
                -1
            }
        };
        println!("[os] pid {} 메모리 해제, process list에서 제거", self.pid);
        code
    }

    // pub이 아니다: kernel 트리(trap 포함)에서만 부를 수 있는 "특권 연산".
    fn disk_read(&self, block: usize) -> Option<u8> {
        self.cpu.assert_kernel_mode("disk_read");
        if block < self.disk.len() {
            Some(self.disk[block])
        } else {
            None
        }
    }
}
