// OSTEP 6.2 Limited Direct Execution 프로토콜(그림 6.2)을 모듈 공개 범위로 흉내 낸다.
// 비유: pub 경계 = 특권 경계. user 모듈은 kernel이 pub으로 연 것(Machine::syscall, 번호 상수)만 쓸 수 있다.
// 한계: 모듈 privacy는 "컴파일 타임" 이름 검사일 뿐 하드웨어 보호가 아니다(../../README.md "비유의 한계").
// 실행: cargo run
//
// 모듈 트리
//   crate
//   ├── kernel          (src/kernel.rs)
//   │   ├── nr          pub: system call 번호 = user와 kernel의 계약
//   │   ├── hw          private: CPU mode, trap table (src/kernel/hw.rs)
//   │   └── trap        private: trap handler, syscall dispatch (src/kernel/trap.rs)
//   └── user            (src/user.rs) 사용자 프로그램
mod kernel;
mod user;

fn main() {
    let mut machine = kernel::boot();
    machine.start_process("hello");
    user::main(&mut machine);
    let code = machine.finish();
    println!("[os] 종료 코드 {code}");
}
