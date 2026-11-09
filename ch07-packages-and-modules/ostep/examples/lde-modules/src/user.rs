// 사용자 프로그램. kernel이 pub으로 연 것만 보인다.
use crate::kernel::{nr, Machine};

pub fn main(m: &mut Machine) {
    println!("  [user] main() 시작");
    let pid = m.syscall(nr::GETPID, 0);
    m.syscall(nr::WRITE, pid);

    let b = m.syscall(nr::READ_DISK, 2);
    m.syscall(nr::WRITE, b);

    let bad = m.syscall(99, 0); // 없는 번호: 커널이 거절하고 -1
    m.syscall(nr::WRITE, bad);

    // 아래 줄의 주석을 풀면 각각 컴파일 에러(= 특권 연산 시도):
    // m.disk_read(2);                         // E0624 method `disk_read` is private
    // let _ = m.pid;                          // E0616 field `pid` of struct `Machine` is private
    // crate::kernel::hw::Cpu::power_on();     // E0603 module `hw` is private

    m.syscall(nr::EXIT, 0);
}
