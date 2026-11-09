# OSTEP 6장 × Rust 7장 — Limited Direct Execution을 모듈 경계로

## 다룰 장

| 항목 | 내용 |
|---|---|
| OSTEP 장 | 6. Mechanism: Limited Direct Execution |
| 로컬 PDF 쪽 | 69~82 (본문 69~80, Homework 82) — `Operating Systems - Three Easy Pieces.pdf`, v0.91 |
| 공식 무료 PDF | <https://pages.cs.wisc.edu/~remzi/OSTEP/cpu-mechanisms.pdf> (목차: <https://pages.cs.wisc.edu/~remzi/OSTEP/>) |

## 왜 Rust 7장과 묶나

- LDE의 "limited"는 **경계**다. 사용자 코드는 직접 실행되지만, 특권 연산은 kernel이 정해 둔 입구(trap table에 등록된 handler)로만 들어갈 수 있다. Rust 모듈도 밖에서는 `pub`으로 연 항목만 부를 수 있다.
- 그래서 이 장의 예제는 **pub 경계 = 특권 경계**로 비유한다: `kernel` 모듈은 `Machine::syscall`과 system call 번호(`pub mod nr`)만 공개하고, CPU mode·trap table·디스크 접근은 private으로 숨긴다. private 자식 모듈(`kernel::hw`, `kernel::trap`)은 부모 안에서만 보인다.
- system call 번호는 user와 kernel이 공유하는 **계약**이고, 구현은 숨긴다. 모듈의 공개 API와 내부 구현을 나누는 것과 같은 설계다.
- 파일로 모듈 나누기(책 7.5)도 커널 소스 구조(`kernel/trap.rs`, `kernel/hw.rs`)로 연습한다. xv6도 `trap.c`, `syscall.c`, `proc.c`로 나뉜다.

### 비유의 한계 (꼭 읽을 것)

| | Rust 모듈 privacy | OS의 user/kernel mode |
|---|---|---|
| 검사 시점 | **컴파일 타임**. 기계어에는 남지 않는다 | **런타임**. CPU가 명령마다 mode bit를 본다 |
| 지키는 주체 | 컴파일러. 협조하는 safe Rust 코드에만 효력 | 하드웨어(mode bit, page table의 user/supervisor 비트). 어떤 바이너리든 |
| 우회 | 같은 프로세스 안에서 `unsafe`·raw pointer로 private 필드 메모리를 쓸 수 있다 | user mode에서 커널 메모리 접근·특권 명령 → 하드웨어 예외, OS가 프로세스 종료 |
| 제어 회수 | 없음. pub 함수 안 무한 루프를 막지 못한다 | **timer interrupt**로 비협조 프로세스에서도 CPU를 되찾는다 |
| 비용 | 경계 넘기 비용 거의 0 (인라인 가능) | system call 1회 수백 ns (이 Mac에서 약 85~230ns 측정) |

즉 모듈 privacy는 **하드웨어 보호가 아니다.** 이 비유는 "입구를 좁히고 계약만 공개한다"는 설계 감각을 익히는 데까지만 쓴다. xv6 포팅에서 진짜 경계는 RISC-V의 privilege mode(U/S/M), `ecall`(trap)·`sret`(return-from-trap), `stvec`(trap 벡터 = trap table), page table의 U 비트가 만든다. 모듈 privacy는 커널 코드끼리의 실수를 줄이는 도구다. 자세한 문답은 `problems/q06_limits.md`.

## 읽기 포인트

| 절 | 꼭 잡을 개념 |
|---|---|
| 도입 | CPU 가상화의 두 과제: **performance**(오버헤드 없이)와 **control**(OS가 통제권 유지). |
| 6.1 Basic Technique | **direct execution**: 프로그램을 CPU에서 그냥 돌린다(그림 6.1). 빠르지만 ① 하면 안 되는 일을 막을 수 없고 ② OS가 끼어들어 프로세스를 바꿀 수 없다. 제한이 없으면 OS는 "그냥 라이브러리"다. |
| 6.2 Restricted Operations | **user mode**(제한됨, I/O 불가 → 시도하면 예외) / **kernel mode**(전부 가능). 사용자가 특권 작업을 하려면 **system call**: **trap** 명령이 kernel로 점프하며 권한을 올리고, 끝나면 **return-from-trap**이 user로 돌아가며 권한을 내린다. 하드웨어는 trap 때 PC·flags 등 레지스터를 프로세스별 **kernel stack**에 저장한다. 점프 목적지는 호출자가 고르지 못한다 → boot 때 OS가 **trap table**(trap handler 주소)을 하드웨어에 알려 준다(이 설정 자체가 특권 명령). 사용자는 **system-call number**로 어떤 서비스인지만 말한다. ASIDE: `open()`이 함수처럼 보이는 이유 = libc 안에 trap을 실행하는 어셈블리가 있다. 그림 6.2: boot 단계와 run 단계의 타임라인. |
| 6.3 Switching Between Processes | 프로세스가 도는 동안 OS는 안 돈다 → 어떻게 CPU를 되찾나? **cooperative**: system call이나 불법 연산(0 나누기 등)으로 trap할 때까지 기다림, 명시적 **yield**. 무한 루프면 재부팅뿐. **non-cooperative**: **timer interrupt**가 몇 ms마다 interrupt handler를 실행(타이머 시작·중지도 특권 연산). 되찾은 뒤 계속 돌릴지 바꿀지는 **scheduler**가 정하고, 바꾸면 **context switch**: 현재 프로세스 레지스터 저장, 다음 프로세스 것 복원, kernel stack 전환. 그림 6.3: 레지스터 저장이 **두 번** — ① interrupt 때 하드웨어가 user regs를 k-stack에 ② `switch()` 때 OS가 kernel regs를 PCB(proc 구조체)에. 그림 6.4: xv6 `swtch` 어셈블리. |
| 6.4 Worried About Concurrency? | system call 처리 중 interrupt가 오면? 간단히는 interrupt 처리 중 **disable interrupts**(너무 오래 끄면 interrupt 유실), 더 정교하게는 **locking**. 동시성 파트(26장~)로 미룸. ASIDE: lmbench로 잰 비용 — 1996년 system call 약 4µs, context switch 약 6µs. 메모리 집약적 OS 작업은 CPU 속도만큼 빨라지지 않는다(Ousterhout). |
| 6.5 Summary | 아기 안전 장치(baby proofing) 비유: boot 때 trap handler 설정과 timer 시작을 해 두고 user mode로 돌린다. TIP: 재부팅도 유용한 도구. 다음 질문: **어떤** 프로세스를 돌릴까 → 7장 scheduling. |

## 세션 진행안

### 세션 1 — trap과 system call (약 75분)

1. **범위**: OSTEP 6.1~6.2, 그림 6.1·6.2 / Rust 7.1~7.3(패키지·크레이트, 모듈, 경로·pub), 7.5(파일로 나누기)
2. **설명**: 그림 6.2의 세 열(OS @ boot·run / Hardware / Program)을 `examples/lde-modules`의 `kernel.rs` / `kernel/hw.rs` / `user.rs`와 대응시킨다. `user.rs`의 주석 처리한 세 줄을 하나씩 풀어 E0624·E0616·E0603을 확인한다. 위 "비유의 한계" 표를 함께 읽는다.
3. **문제**: q01(권한 검사 우회), q02(trap table 설치), q03(mode 전환 예측), q05(dispatch 구현)
4. **피드백**: `answers/`로 채점, "내 풀이 기록" 채우기.
5. **3줄 요약**: 아래 칸.

### 세션 2 — timer interrupt와 context switch, 그리고 측정 (약 75분)

1. **범위**: OSTEP 6.3~6.5, 그림 6.3·6.4, Homework / Rust 7.4(use)
2. **설명**: `examples/timer-switch`를 돌리며 그림 6.3의 레지스터 저장 두 번을 출력에서 찾는다. 이어 `examples/c`의 측정 코드를 실행한다.
3. **문제**: q04(측정값 계산), q06(비유의 한계), `homework/`
4. **피드백**: 내 측정값을 `answers/homework.md`의 값과 비교(환경 의존).
5. **3줄 요약**: 아래 칸.

## 예제

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [lde-modules](examples/lde-modules) | 그림 6.2를 파일 모듈로: `kernel`(pub: `boot`, `Machine::syscall`, `nr`) / `kernel::hw`(private: CPU mode, trap table) / `kernel::trap`(private: dispatch) / `user`. private 메서드 `disk_read`는 trap handler만 부를 수 있다 | `cd examples/lde-modules && cargo run` | `[os@boot] trap table 초기화` → `[hw] return-from-trap … Kernel -> User` → system call마다 `[hw] trap … jump 0x80001000` / `[kernel] sys_…` / `[hw] return-from-trap`. `sys_write: 1`(pid), `sys_write: 4`(disk[2]), `unknown sys call 99`, `sys_write: -1`, `sys_exit(0)`, `[os] 종료 코드 0` (미실행) |
| [timer-switch](examples/timer-switch) | 그림 6.3: timer가 3칸마다 interrupt → 하드웨어가 user regs를 k-stack에 저장 → OS가 `swtch`로 kernel regs를 PCB에 저장·복원(k-stack 전환) → return-from-trap. 각 프로세스가 멈춘 PC에서 다시 시작 | `cd examples/timer-switch && cargo run` | `t= 1 [A] user pc = 0x1004`, `t= 2 … 0x1008`, `t= 3 timer interrupt!` → `switch A -> B`, `k-stack sp = 0x8000b000`, `jump pc = 0x2000` … `t= 6`에 B→A로 `pc = 0x1008`에서 재개, `t= 9`에 A→B로 B가 `0x2008`에서 재개, `t=10 [B] user pc = 0x200c` (미실행) |
| [c/syscall_cost.c](examples/c/syscall_cost.c) | Homework: 타이머 정밀도, 0바이트 `read`·`getppid` 비용, user mode 연산과 비교 | `cc -Wall -O2 -o /tmp/syscall_cost examples/c/syscall_cost.c && /tmp/syscall_cost` | 실행함(clang, macOS, M4 Pro): `gettimeofday` 1µs, `read` 약 225ns, `getppid` 약 85ns, 덧셈 0.22ns. **환경 의존** |
| [c/ctxsw_cost.c](examples/c/ctxsw_cost.c) | Homework: 파이프 두 개 핑퐁(lmbench 방식)으로 context switch 비용 추정 | `cc -Wall -O2 -o /tmp/ctxsw_cost examples/c/ctxsw_cost.c && /tmp/ctxsw_cost` | 실행함(clang, macOS, M4 Pro): 왕복 약 4.4~4.7µs, 왕복/2 약 2.2~2.4µs. macOS는 코어 고정 불가라 코어 간 깨우기 지연이 섞임. **환경 의존** |

## 문제

| 문제 | 유형 | 난이도 | OSTEP 절 |
|---|---|---|---|
| [q01_private_fn.rs](problems/q01_private_fn.rs) | 컴파일될까? | ★☆☆ | 6.2 trap table (권한 검사 우회) |
| [q02_trap_table.rs](problems/q02_trap_table.rs) | 컴파일될까? | ★★☆ | 6.2 trap table 설치는 특권 연산 |
| [q03_mode_predict.rs](problems/q03_mode_predict.rs) | 출력 예측 | ★★☆ | 6.2 그림 6.2 |
| [q04_measure.md](problems/q04_measure.md) | 계산 | ★★☆ | 6장 ASIDE, Homework |
| [q05_dispatch.rs](problems/q05_dispatch.rs) | 구현 | ★★☆ | 6.2 system call 번호 |
| [q06_limits.md](problems/q06_limits.md) | 서술 | ★★★ | 6.2·6.3, 비유의 한계 |

실행: `cd problems && rustc --edition 2021 q01_private_fn.rs`. 정답은 `answers/qNN.md`, Homework는 `homework/README.md` → `answers/homework.md`.

## 3줄 요약

1. 
2. 
3. 
