# OSTEP 7장 Homework (Simulation) — scheduler.py

OSTEP 7장 끝 Homework는 `scheduler.py` 시뮬레이터로 FIFO, SJF, RR의 response time, turnaround time, wait time을 계산해 보는 과제다. 풀이는 [`../answers/homework.md`](../answers/homework.md).

## 시뮬레이터 실행법

```sh
git clone https://github.com/remzi-arpacidusseau/ostep-homework
cd ostep-homework/cpu-sched
python3 scheduler.py -h                          # 옵션 확인
python3 scheduler.py -p SJF -l 200,200,200       # 문제만 출력 (손으로 계산)
python3 scheduler.py -p SJF -l 200,200,200 -c    # -c: 정답(각 작업의 지표와 평균) 출력
python3 scheduler.py -p RR -q 1 -l 100,200,300 -c
```

- `-p`: 정책(FIFO, SJF, RR), `-l`: 작업 길이 목록(쉼표 구분, 모두 시각 0 도착), `-q`: RR time slice, `-c`: 답 보기.
- 먼저 `-c` 없이 돌려 손으로 계산하고, 그다음 `-c`로 맞춰 본다.

## 질문 요지 (원문 7장 Homework, 한국어 요약)

1. 길이 200인 작업 세 개를 SJF와 FIFO로 돌릴 때 response time과 turnaround time을 구하라.
2. 같은 계산을 길이 100, 200, 300인 작업으로 하라.
3. 2와 같은 작업을 RR(time slice 1)로도 계산하라.
4. 어떤 워크로드에서 SJF와 FIFO의 turnaround time이 같아지는가?
5. 어떤 워크로드와 quantum에서 SJF와 RR의 response time이 같아지는가?
6. 작업 길이가 늘면 SJF의 response time은 어떻게 변하나? 시뮬레이터로 경향을 보여라.
7. quantum이 늘면 RR의 response time은 어떻게 변하나? 작업 N개일 때 최악 response time 식을 세워라.

## 확장 과제: Rust로 scheduler.py 일부 짜 보기

`examples/sched-round-robin`을 고쳐 다음을 만든다.

- `std::env::args()`(12장 미리 보기)로 `-p FIFO|SJF|RR -l 100,200,300 -q 1`을 받는다. 처음엔 인자 대신 `main` 안 상수로 시작해도 된다.
- 작업별 `Response / Turnaround / Wait`와 평균을 scheduler.py `-c` 출력과 같은 형식으로 찍는다.
- 위 질문 1~3을 이 프로그램으로 돌려 `answers/homework.md`의 손 계산과 맞춘다.
- Rust 10장 [`ch10-generics-traits-lifetimes/ostep`](../../../ch10-generics-traits-lifetimes/ostep)에서 같은 시뮬레이터를 `trait Scheduler`로 다시 짠다.
