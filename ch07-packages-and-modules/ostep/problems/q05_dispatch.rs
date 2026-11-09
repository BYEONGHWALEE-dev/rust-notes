// 문제 q05 — 유형: 구현 | 난이도: ★★☆ | OSTEP 6.2 system call 번호와 trap handler
// 질문: kernel::trap을 채워라. system call 번호(nr)에 맞는 sys 함수를 부르고, 모르는 번호면 -1을 돌려준다.
//       sys 모듈은 private이라 main은 trap을 거쳐야만 sys 함수에 닿는다.
// 확인: rustc --edition 2021 q05_dispatch.rs && ./q05_dispatch   → "exit(3)" 다음 "ok"
mod kernel {
    pub mod nr {
        pub const GETPID: usize = 1;
        pub const ADD_ONE: usize = 2;
        pub const EXIT: usize = 3;
    }

    mod sys {
        pub fn getpid() -> i64 {
            42
        }

        pub fn add_one(arg: i64) -> i64 {
            arg + 1
        }

        pub fn exit(code: i64) -> i64 {
            println!("exit({code})");
            0
        }
    }

    /// trap handler. xv6의 syscall()처럼 번호로 고른다. 모르는 번호면 -1.
    pub fn trap(num: usize, arg: i64) -> i64 {
        todo!()
    }
}

fn main() {
    use kernel::nr;
    assert_eq!(kernel::trap(nr::GETPID, 0), 42);
    assert_eq!(kernel::trap(nr::ADD_ONE, 9), 10);
    assert_eq!(kernel::trap(nr::EXIT, 3), 0);
    assert_eq!(kernel::trap(999, 0), -1);
    println!("ok");
}
