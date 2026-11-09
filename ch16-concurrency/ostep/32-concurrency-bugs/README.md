# OSTEP 32장 — Common Concurrency Problems

- PDF(v0.91 기준) 379~393쪽. 공식 무료 PDF: https://pages.cs.wisc.edu/~remzi/OSTEP/threads-bugs.pdf (목차: https://pages.cs.wisc.edu/~remzi/OSTEP/)
- Rust 짝: 16장 전체(특히 16.4 `Send`/`Sync`), 9장 panic

## 왜 이 Rust 절과 묶나

- Rust 16장의 제목은 "겁 없는 동시성(fearless concurrency)"이다. 32장으로 그 말의 **정확한 범위**를 잰다.
- **Rust가 막는 것**: data race(safe 코드에서 컴파일 타임에).
- **Rust가 못 막는 것**: deadlock, livelock, atomicity violation·order violation 같은 논리적 race, starvation. 이것들은 컴파일되고 실행 중에 드러난다. 다만 C의 UB(segfault, 쓰레기 값) 대신 panic·poisoning처럼 **정의된 방식으로** 실패하는 경우가 많다.

## 읽기 포인트

| 절 | 꼭 잡을 개념 |
|---|---|
| 32.1 What Types Of Bugs Exist? | Lu 등의 연구: MySQL·Apache·Mozilla·OpenOffice의 동시성 버그 105개 중 non-deadlock 74, deadlock 31. |
| 32.2 Atomicity-Violation | 여러 메모리 접근이 원자적으로 실행되어야 한다는 의도가 강제되지 않음(MySQL `proc_info` 검사 후 사용). 해법: 그 구간 전체를 락으로. |
| 32.2 Order-Violation | A가 B보다 먼저라는 가정이 강제되지 않음(Mozilla의 스레드 초기화). 해법: CV + 상태 변수로 순서 강제. non-deadlock 버그의 **97%**가 이 두 종류. |
| 32.3 Why Do Deadlocks Occur? | 큰 코드베이스의 복잡한 의존성, 캡슐화(`v1.addAll(v2)`가 내부에서 두 락을 잡음). |
| 32.3 Conditions for Deadlock | ① mutual exclusion ② hold-and-wait ③ no preemption ④ circular wait. 넷 다 성립해야 deadlock. |
| 32.3 Prevention | ④ 락 순서(total/partial ordering, 주소 순서), ② 전역 락으로 한 번에, ③ trylock 후 놓기(→ livelock, random backoff), ① lock-free(CAS). |
| 32.3 Avoidance via Scheduling | 누가 어떤 락을 쓸지 미리 알면 스케줄링으로 회피(Banker's). 일반 시스템에는 비현실적. |
| 32.3 Detect and Recover | 가끔 생기면 탐지 후 재시작/롤백. DB에서 흔함. |

## 세션 진행안 (1세션, 60~90분)

1. **범위**: 32.1~32.4.
2. **설명**: q01 분류표로 "Rust가 막는 것/못 막는 것"부터 정리 → `examples/logic-race`(atomicity, order) → `examples/c/lock_order_deadlock.c`와 `examples/deadlock-demo`로 deadlock과 세 가지 대응.
3. **문제**: q01 → q02 → q03 → q04.
4. **피드백**: answers/로 채점.
5. **3줄 요약**.

## 예제

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [c/lock_order_deadlock.c](examples/c/lock_order_deadlock.c) | 두 락을 반대 순서로 잡으면 deadlock, 주소 순서로 잡으면 끝남 | `cc -Wall -o /tmp/lod examples/c/lock_order_deadlock.c -lpthread && /tmp/lod ordered` (`bad`: 멈추면 Ctrl-C) | 실행함(clang, macOS). `ordered`: `T1 got both` / `T2 got both` / `done` (T1·T2 줄 순서는 실행마다 바뀔 수 있음). `bad`: 3번 모두 아무것도 출력하지 않고 멈춤(2초 뒤 kill) |
| [deadlock-demo](examples/deadlock-demo/src/main.rs) | Rust에서도 deadlock은 컴파일된다. `bad`/`ordered`/`trylock` 비교 | `cd examples/deadlock-demo && cargo run --release -- ordered` (`trylock`, `bad`) | 미실행(rustc 없음). `ordered`·`trylock`: `account0 = 2000, account1 = 0, total = 2000`. `bad`: 첫 송금의 sleep 때문에 거의 매번 멈춤 |
| [logic-race](examples/logic-race/src/main.rs) | atomicity violation, order violation이 Rust에서는 panic으로 드러난다. 고친 버전은 한 락/채널 | `cd examples/logic-race && cargo run -- atomicity` (`atomicity-fixed`, `order`, `order-fixed`) | 미실행. 버그 모드: stderr에 panic 메시지 + `atomicity: reader thread panicked` / `order: worker thread panicked` (sleep으로 유도한 타이밍이라 대부분 이렇게 나오지만 보장은 아님). 고친 모드: `reader saw: running` / `atomicity: ok`, `worker uses: initialized` / `order: ok` |

## 문제

| 문제 | 유형 | 난이도 | 주제 |
|---|---|---|---|
| [q01](problems/q01_classify.md) | C 대응(분류) | ★★☆ | 버그 6개 분류, safe Rust가 거부하는가 |
| [q02](problems/q02_check_then_act.rs) | 컴파일될까? + 고쳐 보세요 | ★★☆ | check-then-act atomicity violation |
| [q03](problems/q03_transfer_order.rs) | 고쳐 보세요 | ★★★ | 원형 송금 deadlock, lock ordering, self-deadlock |
| [q04](problems/q04_four_conditions.md) | 계산(추론) | ★★☆ | 네 조건과 prevention/avoidance/detection |

Homework: [homework/README.md](homework/README.md) (vector-*.c 과제)

## 3줄 요약

1. 
2. 
3. 
