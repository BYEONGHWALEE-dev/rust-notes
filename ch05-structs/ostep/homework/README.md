# OSTEP 4장 Homework — 4.1~4.3 관찰 과제

OSTEP 4장 끝 Homework는 시뮬레이터 `process-run.py`로 **프로세스 상태 전이**를 보는 과제라서 상태(4.4)를 다루는 [`../../../ch06-enums-and-match/ostep/homework/README.md`](../../../ch06-enums-and-match/ostep/homework/README.md)에 모았다. 이 장(4.1~4.3)에서는 시뮬레이터 대신 **실제 프로세스를 관찰**하는 과제를 한다. (원문 Homework가 아니라 이 레포가 만든 보충 과제다.)

## 질문

1. `examples/c/addr_space.c`를 두 번 실행하라. code·data·heap·stack 주소가 실행마다 바뀌나? 바뀌어도 그대로인 관계는 무엇인가?
2. 같은 출력에서 code < data < heap < stack 순서가 그림 4.1과 맞나? 맞지 않는 부분이 있으면 왜일지 추측하라.
3. 프로세스가 시작될 때 fd 0, 1, 2가 열려 있고 3은 닫혀 있나? (OSTEP 4.3)
4. `ps -o pid,ppid,stat,comm -p $$`로 지금 셸의 PCB 정보 일부를 보라. `stat` 열의 글자(예: `S`, `R`, `Ss`)는 4.4의 어느 상태에 대응할까? (`man ps`의 `state` 항목)
5. 실행 중인 프로세스의 실제 주소 공간 지도를 보라: macOS `vmmap <pid>`, Linux(`bh_dev`) `cat /proc/<pid>/maps`. `__TEXT`/`r-xp` 같은 구역을 그림 4.1의 code에 대응시켜 보라.

## 실행법

```bash
cc -Wall -o /tmp/addr_space ch05-structs/ostep/examples/c/addr_space.c
/tmp/addr_space a b c; /tmp/addr_space a b c
ps -o pid,ppid,stat,comm -p $$
```

## Rust 확장 과제

`examples/process-creation`의 `load`를 고쳐 **스택에 실제로 argv 문자열을 넣는** 흉내를 내 보라. `Process`에 `stack_bytes: Vec<u8>`(8장 미리 보기) 필드를 두고, 각 인자 문자열 바이트 + `0`(NUL)을 넣은 뒤 SP를 그만큼 줄인다. `hello -v`면 SP가 `0x10000 − 9`가 되어야 한다(`"hello\0"` 6바이트 + `"-v\0"` 3바이트). 실제 OS는 그 뒤 정렬(alignment)을 맞추고 argv 포인터 배열도 넣는다.

주의: `Vec` 필드를 넣으면 `Process`의 `#[derive(Clone, Copy)]`와 `fork`의 `..*parent`가 컴파일되지 않는다. 왜 그런지(`Vec`은 Copy가 아니다 → 참조 너머에서 move 불가, E0204/E0507)와 어떻게 고칠지(`Clone`만 derive하고 `..parent.clone()`)도 같이 풀어 보라.

풀이: `../answers/homework.md`
