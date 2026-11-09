# OSTEP 28장 — Locks

- PDF(v0.91 기준) 310~332쪽. 공식 무료 PDF: https://pages.cs.wisc.edu/~remzi/OSTEP/threads-locks.pdf (목차: https://pages.cs.wisc.edu/~remzi/OSTEP/)
- Rust 짝: 16.3 `Mutex<T>`, 16.4 `Sync`/`Send`, 15.2 `Deref`, 15.3 `Drop`, (미리 보기) 19.1 unsafe
- **로드맵 3단계 "직접 만들기"**: `AtomicBool` 기반 `SpinLock<T>` + Drop으로 해제되는 `SpinLockGuard<T>`(Deref/DerefMut)를 `Mutex<T>`와 같은 모양으로 구현한다. 이것이 **xv6 포팅 마일스톤 2(spinlock)** 로 그대로 이어진다: xv6 `kernel/spinlock.c`의 `acquire`/`release`를 Rust guard 타입으로 옮기는 연습이다.

## 왜 이 Rust 절과 묶나

- 16.3에서 `Mutex<T>`를 "쓰는" 법을 배웠다면, 28장은 그 락을 하드웨어 원자 명령(test-and-set, CAS, fetch-and-add)으로 "만드는" 법이다.
- 직접 만들면 Rust `Mutex<T>` 설계의 이유가 보인다: 락이 데이터를 **소유**(UnsafeCell), lock()이 **guard**를 반환(Deref로 데이터 접근), guard **Drop**이 unlock, 스레드 공유 가능 여부는 **Sync**로 표시.

## 읽기 포인트

| 절 | 꼭 잡을 개념 |
|---|---|
| 28.1~28.2 | lock은 "free/acquired" 상태를 가진 변수. pthread에서는 mutex라 부른다. 큰 락 하나(coarse-grained) vs 자료구조마다 락(fine-grained). |
| 28.3~28.4 Building / Evaluating | 평가 기준 세 가지: **correctness(mutual exclusion)**, **fairness(starvation 없음)**, **performance**(경쟁 없음/CPU 1개 경쟁/여러 CPU 경쟁). |
| 28.5 Controlling Interrupts | 단일 CPU에서 interrupt를 끄면 원자성이 생긴다. 하지만 특권 명령이고, 멀티프로세서에서 소용없고, interrupt를 잃을 수 있다 → 커널 내부의 짧은 구간에서만 쓴다(xv6 `push_off`). |
| 28.6 First Attempt: A Simple Flag | 그냥 변수로 "검사 → 설정"하면 둘 사이에 끼어들어 둘 다 진입한다(그림 28.2 trace). → `examples/c/flag_vs_tas.c`로 실제 확인. |
| 28.6~28.7 Test-And-Set | "새 값 쓰고 이전 값 반환"을 원자적으로 하는 하드웨어 명령(x86 `xchg`)으로 올바른 spin lock. 단일 CPU에서는 **preemptive scheduler**가 있어야 동작. |
| 28.8 Evaluating Spin Locks | 정확 ○, 공정 ✕, CPU 1개면 성능 나쁨(N−1개 스레드가 time slice를 spin으로 낭비), CPU 여럿이면 괜찮음. |
| 28.9 Compare-And-Swap | 기대값과 같을 때만 새 값을 쓰고 실제 값을 반환. test-and-set보다 강력(lock-free 자료구조의 기초). Rust `compare_exchange`. |
| 28.10 LL/SC | load-linked / store-conditional. 그 사이 누가 썼으면 store 실패. **RISC-V(`lr`/`sc`)와 ARM이 이 방식** → xv6-riscv의 원자 연산 바닥. |
| 28.11 Fetch-And-Add | 번호표로 **ticket lock** → 도착 순서대로, starvation 없음. |
| 28.12~28.13 Too Much Spinning / Just Yield | spin 대신 `yield`로 양보. 문맥 전환 비용과 starvation은 남는다. |
| 28.14 Using Queues | 대기열 + `park()`/`unpark()`로 잠들기. guard 변수, `setpark()`로 wakeup/waiting race 방지. Rust `thread::park/unpark`. |
| 28.15 Linux futex | 커널의 대기 큐 + 사용자 공간의 원자 정수 하나. 경쟁 없으면 시스템 콜 없음. |
| 28.16 Two-Phase Locks | 잠깐 spin한 뒤 잠든다(hybrid). 실제 Mutex 구현이 대부분 이 방식. |

## 세션 진행안 (2세션)

**세션 A — 하드웨어 원자 명령과 spin lock (60~90분)**
1. 범위: 28.1~28.10.
2. 설명: `examples/c/flag_vs_tas.c`로 flag 락이 깨지는 것을 직접 보고 → test-and-set으로 고친다 → `examples/spinlock/src/spinlock.rs`를 한 줄씩 읽는다(UnsafeCell, unsafe impl Sync, Ordering).
3. 문제: q04(guard 수명) → q02(Sync) → q01(SpinLock 뼈대 직접 채우기).
4. 피드백 / 5. 3줄 요약.

**세션 B — 공정성과 잠들기 (45~60분)**
1. 범위: 28.11~28.17.
2. 설명: ticket lock(`examples/ticket-lock`) → yield → park/futex → two-phase.
3. 문제: q03(ticket 추적, spin 낭비 계산) + homework 일부(x86.py로 flag.s / test-and-set.s / peterson.s).
4. 피드백 / 5. 3줄 요약.

## 예제

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [c/flag_vs_tas.c](examples/c/flag_vs_tas.c) | 그냥 flag 락(그림 28.1) vs test-and-set vs ticket lock | `cc -Wall -O0 -o /tmp/fvt examples/c/flag_vs_tas.c -lpthread && /tmp/fvt 4 200000 flag` (`tas`, `ticket`도) | 실행함(clang, macOS 14코어). `flag`: `expected=800000 actual=311953`, `204161`, `207804` (**실행마다 다름**, 상호 배제가 깨짐). `tas`, `ticket`: `actual=800000` |
| [spinlock](examples/spinlock/src) | `SpinLock<T>` + `SpinLockGuard<T>`(Deref/DerefMut/Drop), test-and-test-and-set, try_lock | `cd examples/spinlock && cargo run --release` | 미실행(rustc 없음). `counter = 400000` / `try_lock while held: false` / `try_lock after drop: true` |
| [ticket-lock](examples/ticket-lock/src/main.rs) | fetch_add 번호표로 공정한 락, `-- yield`로 yield 대기 | `cd examples/ticket-lock && cargo run --release` (`-- yield`) | 미실행. `counter = 200000`(확정), `max streak by one thread = …`(실행마다 다름, 작은 값 예상) |

## 문제

| 문제 | 유형 | 난이도 | 주제 |
|---|---|---|---|
| [q01](problems/q01_spinlock_skeleton.rs) | 구현 (todo!() 뼈대) | ★★★ | SpinLock<T> 직접 만들기 (로드맵 3단계, xv6 마일스톤 2) |
| [q02](problems/q02_missing_sync.rs) | 컴파일될까? | ★★☆ | `unsafe impl Sync`가 필요한 이유, `T: Send` 조건 |
| [q03](problems/q03_ticket_trace.md) | 계산 | ★★☆ | ticket lock 추적, spin 낭비 시간 |
| [q04](problems/q04_let_underscore.rs) | 출력 예측 | ★★☆ | `let _ =` vs `let _g =` — guard 수명 = critical section |

Homework: [homework/README.md](homework/README.md) (x86.py: flag.s, test-and-set.s, peterson.s 등)

## 미리 보기 표시 (19장)

`UnsafeCell`, `unsafe impl`, raw pointer 역참조(`&*ptr`)는 19.1 "안전하지 않은 러스트"에서 정식으로 배운다. 여기서는 "컴파일러가 증명 못 하는 불변식을 내가 보증하는 표시"로만 이해하면 된다. 각 `unsafe` 옆에 **안전 근거 주석**을 다는 습관을 이 예제에서 들인다.

## 3줄 요약

1. 
2. 
3. 
