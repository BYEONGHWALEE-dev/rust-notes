# OSTEP 4장(4.4~4.5) × Rust 6장 — 프로세스 상태를 enum과 match로

## 다룰 장

| 항목 | 내용 |
|---|---|
| OSTEP 장 | 4. The Abstraction: The Process — 4.4 Process States, 4.5 Data Structures, 4.6 Summary, Homework. 4.1~4.3은 [ch05 ostep](../../ch05-structs/ostep/README.md) |
| 로컬 PDF 쪽 | 50~54 (본문), 56~57 (Homework) — `Operating Systems - Three Easy Pieces.pdf`, v0.91 |
| 공식 무료 PDF | <https://pages.cs.wisc.edu/~remzi/OSTEP/cpu-intro.pdf> (목차: <https://pages.cs.wisc.edu/~remzi/OSTEP/>) |

## 왜 Rust 6장과 묶나

- 프로세스 상태는 "정해진 몇 가지 중 정확히 하나"다. enum이 바로 그 타입이다. C enum과 달리 범위 밖 값(42)이 들어갈 수 없다(q05).
- 상태 전이(그림 4.2)는 (현재 상태, 사건) → 다음 상태 함수다. 튜플에 대한 `match`로 쓰면 그림의 화살표가 코드 한 줄씩에 대응하고, 빠뜨린 경우는 컴파일러가 알려 준다(q01).
- xv6의 SLEEPING(무엇을 기다리는지 `chan`), ZOMBIE(종료 코드)처럼 **상태마다 딸린 데이터**는 데이터를 품은 variant로 표현한다(예제 `proc-table`, q04).
- "빈 칸이 없으면 실패" 같은 process list 연산은 `Option`으로 돌려준다. NULL 검사를 빼먹는 C 커널 버그를 타입으로 막는다(q06).

## 읽기 포인트

| 절 | 꼭 잡을 개념 |
|---|---|
| 4.4 Process States | 세 상태: **Running**(CPU에서 명령 실행 중) / **Ready**(돌 수 있지만 OS가 아직 안 고름) / **Blocked**(I/O 같은 사건을 기다리느라 돌 수 없음). 그림 4.2의 전이: Ready→Running = **scheduled**, Running→Ready = **descheduled**, Running→Blocked = **I/O initiate**, Blocked→Ready = **I/O done**. I/O가 끝나면 Running이 아니라 **Ready**로 간다. |
| 4.4 그림 4.3·4.4 | 트레이스. CPU만 쓰면 하나 끝나고 다음이 돈다. P0이 I/O를 시작하면 Blocked가 되고 그동안 P1이 돈다 → **resource utilization** 향상. I/O 끝난 P0으로 바로 돌아가지 않은 결정이 좋은지는 열린 질문 → **scheduler**가 정할 정책(7~9장). |
| 4.5 Data Structures | OS도 프로그램이라 자료구조가 있다. **process list**(Ready 프로세스 목록, 현재 Running 표시, Blocked 프로세스 추적 → I/O가 끝나면 **올바른** 프로세스를 깨워야 함). **register context**: 멈춘 프로세스의 레지스터를 저장하는 곳, 복원하면 다시 실행 → **context switch**(6장 LDE). |
| 4.5 그림 4.5 | xv6 상태 여섯 개: UNUSED, **EMBRYO**(생성 중인 초기 상태), SLEEPING(=Blocked), RUNNABLE(=Ready), RUNNING, **ZOMBIE**(종료했지만 아직 안 치워진 최종 상태 — 부모가 종료 코드를 확인하고 `wait()`로 거둔다). PCB(Process Control Block) = 프로세스 정보를 담은 C 구조체. |
| 4.6 Summary | 프로세스 = 실행 중인 프로그램. 이제 저수준 **mechanism**(6장)과 고수준 **policy**(7장~)로 CPU 가상화를 만든다. |

## 세션 진행안

### 세션 1 — 상태와 전이 (약 60분)

1. **범위**: OSTEP 4.4 / Rust 6.1(열거형 정의), 6.2(match)
2. **설명**: 그림 4.2를 손으로 그리고 `examples/process-states`의 `next()`와 화살표를 하나씩 대응시킨다. `examples/trace-sim`을 돌려 그림 4.3·4.4와 표를 비교한다.
3. **문제**: q01(빠뜨린 상태), q02(전이 출력 예측), q03(트레이스 손 계산)
4. **피드백**: `answers/`로 채점, "내 풀이 기록" 채우기.
5. **3줄 요약**: 아래 칸.

### 세션 2 — xv6 상태와 process list (약 75분)

1. **범위**: OSTEP 4.5, Homework / Rust 6.1(Option), 6.3(if let)
2. **설명**: `examples/proc-table`에서 `Sleeping { chan }`, `Zombie { exit_code }`가 데이터를 품는 방식과 `allocproc`→`wakeup`→`wait` 흐름을 본다. ch05 ostep의 `pcb-struct`(정수 state)와 비교한다.
3. **문제**: q04(데이터를 품은 상태 기계 구현), q05(C enum, clang 실행), q06(Option 고치기), `homework/`의 Q1~Q7 손 계산
4. **피드백**: Homework는 시뮬레이터 `-c -p`로 확인.
5. **3줄 요약**: 아래 칸.

## 예제

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [process-states](examples/process-states) | 그림 4.2를 `enum State`·`enum Event`와 튜플 `match`로. 허용 전이표와 불가능한 전이 처리(`Option`) | `cd examples/process-states && cargo run` | 전이표 4줄(`Running --Deschedule--> Ready`, `Running --IoInitiate--> Blocked`, `Ready --Schedule--> Running`, `Blocked --IoDone--> Ready`) + 시나리오 6줄, 그중 `Blocked + Schedule = 불가능한 전이, 상태 유지` (미실행) |
| [trace-sim](examples/trace-sim) | 그림 4.3·4.4 트레이스 재현 시뮬레이터. 한 칸마다 (a) I/O 완료 (b) 스케줄 (c) 기록 (d) I/O 진행 (e) 실행 | `cd examples/trace-sim && cargo run` | 그림 4.3: 8칸, 100%. 그림 4.4: 10칸, 3칸에 `P0 initiates I/O`, 7칸에 `P0 I/O done`, 8칸에 `P1 now done`, 10칸에 `P0 now done`, 100%. P0 혼자: 8칸, `5/8 = 62%` (미실행) |
| [proc-table](examples/proc-table) | xv6 여섯 상태(`Sleeping { chan }`, `Zombie { exit_code }`), 고정 크기 process table, `allocproc`(Option), `wakeup(chan)`, `wait`(좀비 거두기)와 칸 재사용 | `cd examples/proc-table && cargo run` | `[1] pid=2 parent=1 SLEEPING(chan=0xd15c)` … `allocproc: 빈 칸 없음 (NPROC = 4)` / `디스크 인터럽트: 1개 깨움` / `wait: pid 3 거둠, exit code 0` / `wait: 거둘 좀비 없음` / 칸 2에 `pid=5 … EMBRYO` (미실행) |

> 이 장의 C 비교 코드는 문제 q05(`problems/q05_c_enum.c`)에 있다. 실행함(clang, macOS): 경고 1개(`-Wswitch`, ZOMBIE 누락), 출력 `RUNNING` / `???` / `???`.

## 문제

| 문제 | 유형 | 난이도 | OSTEP 절 |
|---|---|---|---|
| [q01_nonexhaustive.rs](problems/q01_nonexhaustive.rs) | 컴파일될까? | ★☆☆ | 4.4 Process States |
| [q02_step_predict.rs](problems/q02_step_predict.rs) | 출력 예측 | ★★☆ | 4.4 그림 4.2 |
| [q03_trace.md](problems/q03_trace.md) | 계산 | ★★☆ | 4.4 그림 4.3·4.4 |
| [q04_next_state.rs](problems/q04_next_state.rs) | 구현 | ★★☆ | 4.4 그림 4.2, 4.5 ZOMBIE |
| [q05_c_enum.c](problems/q05_c_enum.c) | C 대응(clang 실행) | ★★☆ | 4.5 그림 4.5 `enum proc_state` |
| [q06_option_alloc.rs](problems/q06_option_alloc.rs) | 고쳐 보세요 | ★★☆ | 4.5 process list |

실행: `cd problems && rustc --edition 2021 q01_nonexhaustive.rs` (Rust), `cc -Wall -o /tmp/q05 q05_c_enum.c && /tmp/q05` (C). 정답은 `answers/qNN.md`, Homework는 `homework/README.md` → `answers/homework.md`.

## 3줄 요약

1. 
2. 
3. 
