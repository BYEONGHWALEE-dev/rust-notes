# OSTEP 4장 Homework (Simulation) — process-run.py

OSTEP 4장 끝의 시뮬레이션 과제. `process-run.py`는 프로세스들이 CPU 명령과 I/O를 섞어 실행할 때 상태(RUN / READY / WAITING / DONE)가 어떻게 바뀌는지 보여 준다. 4.1~4.3 관찰 과제는 [ch05 ostep homework](../../../ch05-structs/ostep/homework/README.md)에 있다.

## 실행법

```bash
git clone https://github.com/remzi-arpacidusseau/ostep-homework
cd ostep-homework/cpu-intro
python3 process-run.py -h                       # 옵션 목록
python3 process-run.py -l 5:100,5:100           # 문제만 출력
python3 process-run.py -l 5:100,5:100 -c -p     # -c: 풀이(트레이스), -p: 통계
```

- `-l X:Y,…` : 프로세스마다 명령 X개, 그중 CPU 명령 비율 Y%(나머지는 I/O). `5:100` = CPU 명령 5개, `1:0` = I/O 1개.
- `-S SWITCH_ON_IO | SWITCH_ON_END` : I/O 시작 시 다른 프로세스로 전환할지.
- `-I IO_RUN_LATER | IO_RUN_IMMEDIATE` : I/O 끝난 프로세스를 바로 돌릴지.
- `-L` : I/O 길이(기본 5로 알고 있다. `-h`로 확인).
- 폴더 이름 `cpu-intro`는 OSTEP 4장 PDF 파일명(`cpu-intro.pdf`) 기준이다. 레포 구조가 바뀌었으면 `process-run.py`가 있는 폴더를 찾을 것.

## 질문 요지

1. `-l 5:100,5:100`: CPU 사용률은 얼마여야 하나? 왜 그렇게 아는가?
2. `-l 4:100,1:0`: CPU만 쓰는 프로세스(4개)와 I/O 하나만 하는 프로세스. 둘 다 끝나는 데 얼마나 걸리나?
3. 순서를 바꿔 `-l 1:0,4:100`: 무엇이 달라지나? 순서가 왜 중요한가?
4. `-l 1:0,4:100 -S SWITCH_ON_END`: I/O 중에도 전환하지 않으면?
5. 같은 프로세스에 `-S SWITCH_ON_IO`: I/O를 기다리는 동안 전환하면?
6. `-l 3:0,5:100,5:100,5:100 -S SWITCH_ON_IO -I IO_RUN_LATER`: I/O가 끝나도 지금 돌던 프로세스가 계속 돈다. 자원이 효율적으로 쓰이나?
7. 같은 조합에 `-I IO_RUN_IMMEDIATE`: 무엇이 달라지나? 방금 I/O를 끝낸 프로세스를 바로 돌리는 것이 왜 좋을 수 있나?
8. `-s 1 -l 3:50,3:50`, `-s 2 …`, `-s 3 …` 같은 무작위 프로세스로 트레이스를 예측해 보라. `-I`와 `-S`를 바꾸면 어떻게 달라지나?

> 원문 Homework에는 `SWITCH ON END`처럼 공백으로 인쇄돼 있지만 실제 옵션 값은 밑줄 `SWITCH_ON_END`다(`-h`로 확인).

## 손으로 풀 때 알아 둘 process-run.py 규칙 (`-c` 출력으로 검증할 것)

- I/O 명령은 실행 칸 1개(`RUN:io`)를 쓰고, 그 뒤 I/O 길이만큼 `WAITING`.
- I/O가 끝나면 그 프로세스는 `io_done` 처리에 CPU 칸 1개를 더 쓴다(최신판 기준). 예전 판에는 이 칸이 없어서 답이 1칸씩 다를 수 있다.
- 이 레포의 `examples/trace-sim`은 그림 4.3·4.4를 재현하려고 만든 단순화 버전이라 `io_done` 칸이 없고 I/O 길이가 3이다. 숫자를 직접 비교하지 말 것.

## Rust 확장 과제

`examples/trace-sim`을 process-run.py에 가깝게 고쳐 보라.

1. 정책을 enum으로: `enum SwitchPolicy { OnIo, OnEnd }`, `enum IoDonePolicy { RunLater, RunImmediate }`. `run()`이 두 값을 받아 규칙 (b)·(a)를 `match`로 가른다.
2. I/O 길이를 매개변수로 받고(기본 5), I/O가 끝난 뒤 `io_done` 칸 1개를 쓰게 한다. 힌트: `enum Instr { Cpu, Io, IoDone }`으로 두고, `Io`를 실행하면 프로그램의 다음 자리에 `IoDone`이 있다고 치거나 `pending_io_done: bool` 필드를 둔다.
3. Q2·Q3·Q6·Q7을 돌려 `answers/homework.md`의 손 계산과 비교한다.

풀이: `../answers/homework.md`
