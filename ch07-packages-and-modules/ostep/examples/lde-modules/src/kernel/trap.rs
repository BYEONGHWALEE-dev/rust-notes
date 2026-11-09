// trap handler. kernel의 자식이라 Machine의 private 필드와 private 메서드(disk_read)를 쓸 수 있다.
use super::nr;
use super::Machine;

pub const TRAP_TABLE_ADDR: usize = 0x8000_1000;

/// system call 번호로 처리 함수를 고른다. xv6는 함수 포인터 배열 syscalls[]를 쓴다(Rust fn 포인터는 19장).
pub fn dispatch(m: &mut Machine, num: usize, arg: i64) -> i64 {
    match num {
        nr::WRITE => {
            println!("  [kernel] sys_write: {arg}");
            0
        }
        nr::GETPID => {
            println!("  [kernel] sys_getpid");
            m.pid as i64
        }
        nr::READ_DISK => {
            println!("  [kernel] sys_read_disk(block {arg})");
            match m.disk_read(arg as usize) {
                Some(b) => b as i64,
                None => -1,
            }
        }
        nr::EXIT => {
            println!("  [kernel] sys_exit({arg})");
            m.exit_code = Some(arg as i32);
            0
        }
        _ => {
            println!("  [kernel] unknown sys call {num}");
            -1
        }
    }
}
