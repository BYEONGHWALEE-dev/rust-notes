// 문제 q03 — 유형: 출력 예측 | 난이도: ★★☆ | OSTEP 6.2 그림 6.2 (trap / return-from-trap)
// 질문: (1) 출력 8줄을 예측하라. mode 전환(switches)은 모두 몇 번인가?
//       (2) main에서 `kernel::handlers::run(1)`을 직접 부르면 컴파일될까? 이유는?
mod kernel {
    pub struct Cpu {
        switches: u32,
        user: bool,
    }

    impl Cpu {
        pub fn boot() -> Cpu {
            Cpu {
                switches: 0,
                user: false,
            }
        }

        pub fn enter_user(&mut self) {
            self.toggle("return-from-trap");
        }

        pub fn syscall(&mut self, num: u32) -> i32 {
            self.toggle("trap");
            let r = handlers::run(num);
            self.toggle("return-from-trap");
            r
        }

        pub fn switches(&self) -> u32 {
            self.switches
        }

        fn toggle(&mut self, why: &str) {
            self.user = !self.user;
            self.switches += 1;
            println!("{why} -> {}", if self.user { "user" } else { "kernel" });
        }
    }

    mod handlers {
        pub fn run(num: u32) -> i32 {
            println!("  handler({num})");
            match num {
                1 | 2 => num as i32 * 10,
                _ => -1,
            }
        }
    }
}

fn main() {
    let mut cpu = kernel::Cpu::boot();
    cpu.enter_user();
    let a = cpu.syscall(1);
    let b = cpu.syscall(7);
    println!("a={a} b={b} switches={}", cpu.switches());
}
