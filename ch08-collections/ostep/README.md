# OSTEP 7장 Scheduling: Introduction — Rust 8장(컬렉션)과 함께

## 다룰 OSTEP 장

| 장 | 영문 제목 | PDF 쪽(책 전체 PDF 기준) | 공식 무료 PDF |
|---|---|---|---|
| 7 | Scheduling: Introduction | 83–94 | https://pages.cs.wisc.edu/~remzi/OSTEP/cpu-sched.pdf |

목차 페이지: https://pages.cs.wisc.edu/~remzi/OSTEP/

## 왜 Rust 8장과 묶나

- 스케줄러의 핵심 자료구조는 작업 목록(`Vec<Job>`)과 준비 큐(run queue)다. FIFO는 Vec을 그대로, SJF는 정렬한 Vec, RR은 `VecDeque`의 `pop_front`/`push_back`이다.
- "실행 중인 작업 참조를 쥔 채 큐에 push"는 Rust 8.1의 "요소 참조 + push = 빌림 에러"와 똑같은 상황이다. OS에서 running 프로세스가 ready 큐에서 빠지는 이유와도 연결된다.
- 큐에는 작업 인덱스만, 작업 상태는 Vec 하나에 두는 설계는 커널이 run queue에 PCB 포인터만 거는 방식과 같고, 소유권 충돌도 피한다.

## 읽기 포인트

- **7.1 Workload Assumptions**: 다섯 가지 가정(같은 길이, 동시 도착, 끝까지 실행, I/O 없음, 길이를 앎). 이 장은 가정을 하나씩 풀면서 정책을 바꾼다.
- **7.2 Scheduling Metrics**: turnaround time = T_completion - T_arrival. 성능(performance)과 공정성(fairness)은 자주 충돌한다.
- **7.3 FIFO**: 단순하지만 긴 작업이 앞에 있으면 짧은 작업이 줄줄이 기다리는 convoy effect.
- **7.4 SJF**: 동시 도착이면 평균 turnaround 최적. 늦게 온 짧은 작업에는 비선점(non-preemptive)이라 소용없다.
- **7.5 STCF(PSJF)**: 새 작업이 오면 남은 시간이 가장 짧은 작업으로 선점(preemptive). timer interrupt와 context switch가 있어야 가능.
- **7.6 Response time**: T_firstrun - T_arrival. interactive 사용자에게 중요한 새 metric.
- **7.7 Round Robin**: time slice(scheduling quantum)만큼 돌고 다음 작업으로. response에는 좋고 turnaround에는 나쁘다. slice가 너무 짧으면 context switch 비용이 지배 → amortization.
- **7.8 Incorporating I/O**: I/O 중인 작업은 blocked. CPU burst 하나하나를 작업으로 보면 I/O와 CPU를 겹쳐(overlap) 이용률이 오른다.
- **7.9 No More Oracle**: 실제 OS는 작업 길이를 모른다 → 과거로 미래를 예측하는 MLFQ(8장, `../../ch10-generics-traits-lifetimes/ostep`의 선택 과제).

## 세션 진행안

### 세션 1 — 가정과 metric, FIFO·SJF (7.1–7.4)
1. 범위: 7.1–7.4, Rust 8.1 벡터.
2. 설명: 다섯 가정, turnaround 정의, convoy effect. `examples/sched-fifo-sjf`를 읽고 FIFO와 SJF의 차이가 "정렬 한 줄"임을 확인.
3. 문제: q01(계산), q04(컴파일될까?), q02의 1번만(계산).
4. 피드백: `answers/`로 채점하고 틀린 계산 단계를 "내 풀이 기록"에 남긴다.
5. 3줄 요약.

### 세션 2 — STCF·RR·I/O (7.5–7.8)
1. 범위: 7.5–7.8.
2. 설명: 선점, response time, time slice trade-off, I/O overlap. `examples/sched-stcf-arrivals`, `examples/sched-round-robin` 실행 결과를 손 계산과 비교.
3. 문제: q02 나머지, q03, q05(구현), q06(계산). 시간이 남으면 `homework/` 질문 1~3.
4. 피드백.
5. 3줄 요약.

## 예제

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [sched-fifo-sjf](examples/sched-fifo-sjf) | `Vec<Job>`을 순서대로 돌리면 FIFO, 길이로 정렬하면 SJF. convoy effect | `cd examples/sched-fifo-sjf && cargo run` | [output.txt](examples/sched-fifo-sjf/output.txt): FIFO 평균 turnaround 110 / SJF 50 |
| [sched-round-robin](examples/sched-round-robin) | `VecDeque` 준비 큐로 RR. slice 1·10·100 비교, slice가 크면 FIFO와 같아짐 | `cd examples/sched-round-robin && cargo run` | [output.txt](examples/sched-round-robin/output.txt): slice 1 → response 1.00 / turnaround 59.67 |
| [sched-stcf-arrivals](examples/sched-stcf-arrivals) | 늦게 도착한 짧은 작업. 비선점 SJF vs 선점 STCF 타임라인 | `cd examples/sched-stcf-arrivals && cargo run` | [output.txt](examples/sched-stcf-arrivals/output.txt): SJF 103.33 / STCF 50.00 |

> 이 Mac에는 Rust가 없어 예제를 실행하지 않았다. `output.txt`는 손 계산과 같은 규칙의 Python 계산으로 맞춘 **예상 출력**이다. 실행 후 다르면 고친다.

## 문제

| 문제 | 유형 | 난이도 | OSTEP 절 | 정답 |
|---|---|---|---|---|
| [q01_fifo_vs_sjf.md](problems/q01_fifo_vs_sjf.md) | 계산 | ★☆☆ | 7.3, 7.4 | [q01](answers/q01.md) |
| [q02_sjf_vs_stcf_arrivals.md](problems/q02_sjf_vs_stcf_arrivals.md) | 계산 | ★★☆ | 7.4, 7.5 | [q02](answers/q02.md) |
| [q03_rr_time_slice.md](problems/q03_rr_time_slice.md) | 계산 | ★★☆ | 7.7 | [q03](answers/q03.md) |
| [q04_ready_queue_borrow.rs](problems/q04_ready_queue_borrow.rs) | 컴파일될까? | ★☆☆ | 7.7 + Rust 8.1 | [q04](answers/q04.md) |
| [q05_rr_trace.rs](problems/q05_rr_trace.rs) | 구현 | ★★☆ | 7.7 | [q05](answers/q05.md) |
| [q06_io_overlap.md](problems/q06_io_overlap.md) | 계산 | ★★☆ | 7.8 | [q06](answers/q06.md) |
| [homework](homework/README.md) | 시뮬레이션 | ★★☆ | 7장 Homework | [homework](answers/homework.md) |

## 3줄 요약

1. 
2. 
3. 
