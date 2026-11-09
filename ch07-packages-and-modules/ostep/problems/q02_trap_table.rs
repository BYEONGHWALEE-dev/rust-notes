// 문제 q02 — 유형: 컴파일될까? | 난이도: ★★☆ | OSTEP 6.2 trap table ("자기 trap table을 설치할 수 있다면?")
// 질문: 컴파일될까? 안 된다면 몇 번째 줄에서 어떤 에러가? TrapTable이 pub인데도 왜 막히나?
//       에러 줄을 지우면 출력은?
mod kernel {
    pub struct TrapTable {
        syscall_handler: usize,
    }

    impl TrapTable {
        pub fn install_at_boot() -> TrapTable {
            TrapTable {
                syscall_handler: 0x8000_1000,
            }
        }

        pub fn handler(&self) -> usize {
            self.syscall_handler
        }
    }
}

fn main() {
    let t = kernel::TrapTable::install_at_boot();
    println!("{:#x}", t.handler());
    let evil = kernel::TrapTable { syscall_handler: 0xdead_beef };
    println!("{:#x}", evil.handler());
}
