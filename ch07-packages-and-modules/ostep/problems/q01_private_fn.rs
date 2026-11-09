// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | OSTEP 6.2 Problem #1: Restricted Operations (trap table)
// 질문: 사용자 코드(main)가 권한 검사를 건너뛰고 커널 내부 함수로 바로 들어가려 한다.
//       컴파일될까? 안 된다면 몇 번째 줄에서 어떤 에러가? OSTEP 6.2에서 "호출자가 점프할 주소를
//       고르게 두면 안 되는 이유"로 든 예와 연결해 설명하라.
mod kernel {
    pub fn sys_write(msg: &str) {
        check_permission();
        disk_write(msg);
    }

    fn check_permission() {
        println!("permission ok");
    }

    fn disk_write(msg: &str) {
        println!("disk <- {msg}");
    }
}

fn main() {
    kernel::sys_write("hello");
    kernel::disk_write("bypass");
}
