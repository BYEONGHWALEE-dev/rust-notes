# OSTEP 7장(이어서) + 8장 MLFQ(선택) — Rust 10장(제네릭·트레이트·라이프타임)과 함께

## 다룰 OSTEP 장

| 장 | 영문 제목 | PDF 쪽(책 전체 PDF 기준) | 공식 무료 PDF | 범위 |
|---|---|---|---|---|
| 7 | Scheduling: Introduction | 83–94 | https://pages.cs.wisc.edu/~remzi/OSTEP/cpu-sched.pdf | 필수(ch08 ostep에서 이어서) |
| 8 | Scheduling: The Multi-Level Feedback Queue | 95–106 | https://pages.cs.wisc.edu/~remzi/OSTEP/cpu-sched-mlfq.pdf | **선택 도전**(로드맵 1단계 범위 밖) |

목차 페이지: https://pages.cs.wisc.edu/~remzi/OSTEP/

## 왜 Rust 10장과 묶나

- OSTEP의 **mechanism vs policy** 분리를 Rust로 쓰면 trait가 된다. "다음 작업 고르기"만 `trait Scheduler`로 두고 FIFO·SJF·STCF·RR을 각각 구현하면, 시뮬레이터(메커니즘)는 `fn simulate<S: Scheduler>` 하나로 끝난다.
- C 커널은 정책 교체를 함수 포인터 테이블(`void *` + ops 구조체)로 한다. Rust는 트레이트 바운드로 "이 타입은 정책 인터페이스를 지킨다"를 컴파일 때 검사하고, 단형화로 간접 호출 비용도 없다.
- 스케줄러가 "고른 작업"을 참조로 들고 있으면 라이프타임 문제가 생긴다. 인덱스를 돌려주는 설계(`(usize, u32)`)가 왜 편한지 라이프타임 에러로 체감한다.

## 읽기 포인트

7장(복습 겸 정리, 자세한 요약은 [ch08 ostep README](../../ch08-collections/ostep/README.md#읽기-포인트)):
- 정책은 "누구를(SJF/STCF/RR) 얼마나(끝까지/1 tick/quantum) 돌리나"의 조합으로 볼 수 있다.
- turnaround와 response는 trade-off. STCF는 turnaround, RR은 response에 최적에 가깝다.

8장 MLFQ (선택):
- **8.1 Basic Rules**: 우선순위가 다른 여러 큐. 작업의 우선순위를 **관찰한 행동**으로 바꾼다(길이를 모르니 과거로 예측).
- **8.2 Attempt #1 How To Change Priority**: 새 작업은 최상위, slice를 다 쓰면 강등, 그 전에 양보(I/O)하면 유지. 짧은 작업은 위에서 금방 끝나 SJF를 흉내 낸다.
- 문제점: **starvation**(interactive 작업이 많으면 바닥의 긴 작업이 못 돈다), **gaming**(slice 끝나기 직전 I/O로 우선순위 유지), 행동이 바뀌는 작업.
- **8.3 Attempt #2 Priority Boost**: 주기 S마다 전부 최상위로(Rule 5). S는 "voo-doo constant".
- **8.4 Attempt #3 Better Accounting**: 한 level에서 쓴 시간을 누적해 allotment를 넘으면 강등(새 Rule 4). gaming 방지.
- **8.5 Tuning**: 큐 수, 큐별 quantum(위는 짧게, 아래는 길게), boost 주기. Solaris TS 표, FreeBSD decay-usage, 사용자 힌트(`nice`).
- **8.6 Summary**: 규칙 1~5 요약 —
  1. Priority(A) > Priority(B)면 A가 돈다.
  2. 같으면 RR.
  3. 새 작업은 최상위 큐.
  4. 한 level에서 allotment를 다 쓰면(양보 횟수와 무관하게) 한 단계 강등.
  5. 주기 S마다 모든 작업을 최상위로.

## 세션 진행안

### 세션 1 — trait Scheduler와 제네릭 시뮬레이터 (OSTEP 7장 정리)
1. 범위: Rust 10.1–10.2, OSTEP 7.3–7.7 복습.
2. 설명: mechanism/policy 분리. `examples/scheduler-trait`에서 trait 정의 → 4개 impl → `simulate<S: Scheduler>` 흐름을 읽는다. `examples/metric-trait`로 default method와 바운드를 본다.
3. 문제: q01(구현), q02(컴파일될까?), q03(컴파일될까?), q05(출력 예측).
4. 피드백.
5. 3줄 요약.

### 세션 2 — 라이프타임 + (선택) MLFQ
1. 범위: Rust 10.3, (선택) OSTEP 8장.
2. 설명: 두 참조 중 하나를 돌려주는 함수, 인덱스를 돌려주는 설계. 시간이 되면 MLFQ 규칙 1~5.
3. 문제: q04(컴파일될까?), (선택) q06(MLFQ 구현 도전), `homework/` 1번.
4. 피드백.
5. 3줄 요약.

## 예제

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [scheduler-trait](examples/scheduler-trait) | `trait Scheduler { fn pick_next(...) }` + FIFO/SJF/STCF/RR 구현, `simulate<S: Scheduler>`, `impl Display for Report`, 라이프타임이 붙은 `better_turnaround` | `cd examples/scheduler-trait && cargo run` | [output.txt](examples/scheduler-trait/output.txt): 동시 도착 SJF 50.00, 늦은 도착 STCF 50.00 vs SJF 103.33 |
| [metric-trait](examples/metric-trait) | 지표(turnaround/response/wait)를 trait로. default method, `fn worst<'a, M: Metric>(...) -> Option<&'a JobReport>` | `cd examples/metric-trait && cargo run` | [output.txt](examples/metric-trait/output.txt) |

> 이 Mac에는 Rust가 없어 예제를 실행하지 않았다. `output.txt`는 같은 규칙의 Python 계산으로 맞춘 **예상 출력**이다.

## 문제

| 문제 | 유형 | 난이도 | 관련 | 정답 |
|---|---|---|---|---|
| [q01_impl_schedulers.rs](problems/q01_impl_schedulers.rs) | 구현 | ★★☆ | OSTEP 7.4, 7.7 / Rust 10.2 | [q01](answers/q01.md) |
| [q02_missing_bound.rs](problems/q02_missing_bound.rs) | 컴파일될까? | ★☆☆ | Rust 10.2 트레이트 바운드 | [q02](answers/q02.md) |
| [q03_debug_bound.rs](problems/q03_debug_bound.rs) | 컴파일될까? | ★☆☆ | Rust 10.2 여러 바운드 | [q03](answers/q03.md) |
| [q04_shorter_lifetime.rs](problems/q04_shorter_lifetime.rs) | 컴파일될까? | ★★☆ | OSTEP 7.5 / Rust 10.3 | [q04](answers/q04.md) |
| [q05_predict_simulate.md](problems/q05_predict_simulate.md) | 출력 예측 | ★★☆ | OSTEP 7.7 / Rust 10.1 | [q05](answers/q05.md) |
| [q06_mlfq_challenge.rs](problems/q06_mlfq_challenge.rs) | 구현(도전, **선택·로드맵 범위 밖**) | ★★★ | OSTEP 8.1–8.5 | [q06](answers/q06.md) |
| [homework](homework/README.md) | 시뮬레이션 | ★★☆ | 7장 + 8장(선택) Homework | [homework](answers/homework.md) |

## 3줄 요약

1. 
2. 
3. 
