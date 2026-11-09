# OSTEP 7장(이어서) + 8장 MLFQ Homework

7장 scheduler.py 질문 1~3의 손 계산은 Rust 8장 쪽 [`ch08-collections/ostep/answers/homework.md`](../../../ch08-collections/ostep/answers/homework.md)에 있다. 여기서는 그 결과를 이 장의 trait 시뮬레이터로 다시 재현하고, 선택으로 8장 mlfq.py를 다룬다. 풀이는 [`../answers/homework.md`](../answers/homework.md).

## 1. 7장 scheduler.py — trait 시뮬레이터로 재현

```sh
git clone https://github.com/remzi-arpacidusseau/ostep-homework
cd ostep-homework/cpu-sched
python3 scheduler.py -p RR -q 1 -l 100,200,300 -c
```

과제:
1. `examples/scheduler-trait`의 `main`에 `-l 200,200,200`, `-l 100,200,300` 워크로드를 넣어 FIFO, SJF, RR(q=1) 결과를 찍고 scheduler.py `-c` 출력과 맞춘다.
2. `Report`에 평균 wait time(turnaround - 길이)을 추가한다. `JobReport`에 `length`가 필요하다.
3. 질문 7(quantum이 커질 때 RR response time)을 `for q in [1, 10, 50, 100, 200]` 루프로 돌려 표로 만든다.

## 2. 8장 mlfq.py (선택, 로드맵 범위 밖)

```sh
cd ostep-homework/cpu-sched-mlfq
python3 mlfq.py -h
python3 mlfq.py -n 2 -j 2 -m 20 -M 0 -s 1      # 큐 2개, 작업 2개, 최대 길이 20, I/O 끔
python3 mlfq.py -n 2 -j 2 -m 20 -M 0 -s 1 -c   # -c: 답
```

옵션 이름은 `-h`로 꼭 확인한다(위 플래그 의미: `-n` 큐 수, `-j` 작업 수, `-m` 최대 길이, `-M` I/O 빈도, `-s` seed. 기억에 의존한 것이라 다르면 `-h`가 맞다).

질문 요지 (원문 8장 Homework, 한국어 요약):
1. 작업 2개, 큐 2개로 무작위 문제를 몇 개 만들어 MLFQ 실행 trace를 손으로 계산하라(길이 제한, I/O 끄기).
2. 본문의 예(그림 8.2~8.7)를 재현하려면 시뮬레이터를 어떻게 설정하나?
3. 시뮬레이터를 RR처럼 동작하게 하려면 파라미터를 어떻게 두나?
4. 옛 Rule 4a/4b(`-S`)를 이용해 한 작업이 특정 구간 CPU의 99%를 차지하는 워크로드를 만들어라.
5. 최상위 큐 quantum이 10 ms일 때, 오래 도는 작업 하나가 최소 5% CPU를 받으려면 얼마나 자주 boost(`-B`)해야 하나?
6. I/O를 마친 작업을 큐의 어느 끝에 넣을지(`-I`)를 바꾸면 무엇이 달라지나?

## 확장 과제: Rust로 mlfq.py 일부 짜 보기

`problems/q06_mlfq_challenge.rs`를 푼 뒤:
- level별 quantum과 allotment를 분리한다(`quanta: Vec<u32>`, `allotments: Vec<u32>`).
- 작업 모델에 "CPU burst 길이 + I/O 길이"를 넣고 simulate에 blocked 목록을 추가해 질문 4(gaming)와 질문 5(boost 주기)를 재현한다.
