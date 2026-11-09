# OSTEP 4장 Homework 풀이 (process-run.py)

> 검증: 손 계산. 시뮬레이터는 실행하지 않았다. **모든 답을 `-c -p` 옵션으로 확인할 것.** 가정: I/O 길이 5, I/O 뒤 `io_done` 칸 1개(최신판), 기본 정책 `SWITCH_ON_IO` + `IO_RUN_LATER`. `io_done` 칸이 없는 예전 판이면 I/O가 있는 문제의 답이 칸 수만큼 줄어든다.

## Q1. `-l 5:100,5:100`

P0이 1~5, P1이 6~10. 총 **10칸**, CPU 사용률 **100%**. I/O가 없으니 CPU가 놀 이유가 없다.

## Q2. `-l 4:100,1:0`

| 시간 | P0 | P1 |
|---|---|---|
| 1~4 | RUN:cpu | READY |
| 5 | DONE | RUN:io |
| 6~10 | DONE | WAITING |
| 11 | DONE | RUN:io_done |

총 **11칸**. CPU는 1~5, 11에 일한다(6칸, 약 55%). I/O는 6~10(5칸). P1이 늦게 시작해서 I/O와 CPU가 전혀 겹치지 않았다.

## Q3. `-l 1:0,4:100`

| 시간 | P0 | P1 |
|---|---|---|
| 1 | RUN:io | READY |
| 2~5 | WAITING | RUN:cpu |
| 6 | WAITING | DONE |
| 7 | RUN:io_done | DONE |

총 **7칸**. 순서가 중요하다: I/O를 먼저 시작하면 기다리는 동안 P1이 CPU를 쓴다(겹침, overlap). Q2보다 4칸 빠르다. 6번째 칸은 CPU가 논다.

## Q4. `-l 1:0,4:100 -S SWITCH_ON_END`

1 P0 io → 2~6 WAITING(CPU 놂, P1은 READY로 대기) → 7 io_done → 8~11 P1. 총 **11칸**. 전환하지 않으니 Q2처럼 겹침이 사라진다.

## Q5. `-l 1:0,4:100 -S SWITCH_ON_IO`

Q3과 같다. 총 **7칸**.

## Q6. `-l 3:0,5:100,5:100,5:100 -S SWITCH_ON_IO -I IO_RUN_LATER`

| 시간 | 일어나는 일 |
|---|---|
| 1 | P0 io (첫 번째) |
| 2~6 | P1 cpu ×5 (P0 WAITING. 6칸째 끝에 P0의 I/O 완료 → READY) |
| 7~11 | P2 cpu ×5 (RUN_LATER: P0은 READY로 기다림. 다음 차례는 P2) |
| 12~16 | P3 cpu ×5 |
| 17, 18 | P0 io_done, P0 io (두 번째) |
| 19~23 | P0 WAITING, **CPU 놂** |
| 24, 25 | P0 io_done, P0 io (세 번째) |
| 26~30 | WAITING, **CPU 놂** |
| 31 | P0 io_done |

총 **31칸**. CPU가 10칸 논다. 효율적이지 않다: P0의 I/O 두 번을 다른 프로세스의 CPU 작업과 겹칠 기회를 놓쳤다.

## Q7. 같은 조합 + `-I IO_RUN_IMMEDIATE`

| 시간 | 일어나는 일 |
|---|---|
| 1 | P0 io |
| 2~6 | P1 cpu ×5 (끝) |
| 7, 8 | P0 io_done, P0 io (I/O 끝나자 즉시 P0) |
| 9~13 | P2 cpu ×5 (P0 WAITING과 겹침) |
| 14, 15 | P0 io_done, P0 io |
| 16~20 | P3 cpu ×5 (겹침) |
| 21 | P0 io_done |

총 **21칸**. I/O를 자주 하는 프로세스(I/O-bound)를 바로 돌리면 금방 다음 I/O를 시작해서 디스크와 CPU를 동시에 바쁘게 만든다. 그래서 대화형·I/O 위주 작업에 우선권을 주는 스케줄러가 많다(OSTEP 8장 MLFQ의 동기).

## Q8. 무작위 프로세스

`-s` 시드마다 명령 구성이 달라서 손 계산 답을 미리 적을 수 없다. 먼저 `-c` 없이 실행해 명령 목록을 보고 표를 그린 뒤 `-c`로 확인할 것. 일반적인 경향: I/O가 있으면 `SWITCH_ON_IO`가 `SWITCH_ON_END`보다 항상 같거나 빠르다. `IO_RUN_IMMEDIATE`는 I/O를 다시 할 프로세스가 있을 때 이득이고, 그렇지 않으면 차이가 거의 없다.

## Rust 확장 과제 힌트 (미실행)

```rust
#[derive(Clone, Copy)]
enum SwitchPolicy { OnIo, OnEnd }

// (b) 스케줄 단계
let may_switch = match policy {
    SwitchPolicy::OnIo => true,
    SwitchPolicy::OnEnd => current_is_done, // 현재 프로세스가 DONE일 때만 다른 프로세스를 고른다
};
```
`SwitchPolicy::OnEnd`에서는 "현재 프로세스"를 `Option<usize>`로 따로 기억해야 한다. Blocked여도 CPU를 놓지 않기 때문이다.
