# OSTEP 26장 — Concurrency: An Introduction

- PDF(v0.91 기준) 284~298쪽. 공식 무료 PDF: https://pages.cs.wisc.edu/~remzi/OSTEP/threads-intro.pdf (목차: https://pages.cs.wisc.edu/~remzi/OSTEP/)
- Rust 짝: 16.1 스레드, 16.3 공유 상태 동시성

## 왜 이 Rust 절과 묶나

- OSTEP 26장은 "스레드 = 주소 공간을 공유하는 실행 흐름"이고 공유 변수 `counter++`가 race condition을 만든다는 것을 보여 준다.
- Rust 16장은 같은 코드를 **컴파일 단계에서 거부**한다. C에서는 실행해 봐야 알 수 있는 버그가 Rust에서는 E0373/E0133 같은 에러가 된다. 두 언어로 같은 카운터를 짜 보면 "Rust가 무엇을 막아 주는가"가 손에 잡힌다.

## 읽기 포인트

| 절 | 꼭 잡을 개념 |
|---|---|
| 26 도입 | thread는 PC와 레지스터, **자기 스택**을 따로 갖지만 code·heap·전역 변수는 공유한다. 문맥 전환 시 TCB(thread control block)에 레지스터를 저장한다. 주소 공간을 바꾸지 않으므로 프로세스 전환보다 싸다. 스레드를 쓰는 이유: parallelism(여러 CPU 활용), I/O 대기 중에도 다른 일 하기(overlap). |
| 26.1 Thread Creation | 스레드 두 개를 만들면 **실행 순서는 스케줄러가 정한다.** 출력 순서가 실행마다 다를 수 있다. → Rust 16.1 예제 16-1과 같은 이야기. |
| 26.2 Shared Data | 두 스레드가 전역 `counter`를 1천만 번씩 증가시키면 2천만이 아니라 실행마다 다른 값이 나온다. |
| 26.3 Uncontrolled Scheduling | `counter++` = load/add/store 세 명령. 그 사이에 timer interrupt로 전환되면 갱신이 사라진다. **race condition**(data race), **critical section**, **mutual exclusion**, **indeterminate** 프로그램이라는 용어 정의. |
| 26.4 The Wish For Atomicity | 원하는 건 critical section을 "중간 상태 없이 통째로(atomic)" 실행하는 것. 하드웨어가 주는 몇 가지 원자 명령(synchronization primitives)과 OS 도움으로 lock을 만든다(28장). |
| 26.5 One More Problem: Waiting | 한 스레드가 다른 스레드를 **기다리는** 문제도 있다 → condition variable(30장). |
| 26.6 Why in OS Class? | OS 커널 자체가 최초의 동시성 프로그램이다(interrupt, 파일 시스템 자료구조). xv6 커널도 마찬가지다. |

## 세션 진행안 (1세션, 60~90분)

1. **범위**: 26.1~26.4 + Rust 16.1, 16.3 복습.
2. **설명**: `examples/c/race_counter.c`를 직접 돌려 틀린 값을 본다 → 손 계산(q03)으로 원인을 확인 → Rust에서는 같은 코드가 왜 컴파일 안 되는지(q01, q02) → `examples/counter-fix`로 세 가지 해결법 비교.
3. **문제**: q01 → q02 → q03 → q04 순.
4. **피드백**: answers/로 채점, 틀린 이유를 "내 풀이 기록"에.
5. **3줄 요약**: 아래 칸을 채운다.

## 예제

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [c/race_counter.c](examples/c/race_counter.c) | 보호 없는 카운터의 race, mutex·C11 atomic으로 고친 결과 | `cc -Wall -O0 -o /tmp/race examples/c/race_counter.c -lpthread && /tmp/race 1000000 none` (모드: `none`/`mutex`/`atomic`) | 실행함(clang, macOS 14코어). `none`: `actual=1006719`, `1006074`, `1006727` (**실행마다 다름**). `mutex`/`atomic`: `actual=2000000` |
| (같은 파일, TSan) | ThreadSanitizer가 data race를 실행 중에 잡아낸다 | `cc -g -fsanitize=thread -o /tmp/race_tsan examples/c/race_counter.c && /tmp/race_tsan 1000 none` | 실행함. `WARNING: ThreadSanitizer: data race ... Write of size 8 ... by thread T2 ... Previous write ... by thread T1 ... Location is global 'counter'` |
| [counter-fix](examples/counter-fix/src/main.rs) | 같은 카운터를 Arc<Mutex>, AtomicUsize, join 반환값 세 방법으로 | `cd examples/counter-fix && cargo run --release` | 미실행(rustc 없음). 세 줄 모두 `expected=2000000 actual=2000000` (join 뒤 출력이라 확정) |

## 문제

| 문제 | 유형 | 난이도 | 주제 |
|---|---|---|---|
| [q01](problems/q01_static_mut_counter.rs) | 컴파일될까? | ★☆☆ | C 전역 카운터를 `static mut`으로 |
| [q02](problems/q02_borrow_counter.rs) | 고쳐 보세요 | ★★☆ | 지역 카운터를 빌리는 두 스레드 |
| [q03](problems/q03_interleaving_calc.md) | 계산 | ★★☆~★★★ | interleaving 손 계산, 최솟값 |
| [q04](problems/q04_atomic_impl.rs) | 구현 | ★★☆ | AtomicUsize fetch_add |

Homework: [homework/README.md](homework/README.md) (x86.py 시뮬레이터)

## 3줄 요약

1. 
2. 
3. 
