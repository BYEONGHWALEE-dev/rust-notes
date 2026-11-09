# OSTEP 13·17장 Homework 안내

원문 질문을 옮기지 않고 요지만 적는다. 정확한 문구는 각 장 PDF 의 Homework 절을 본다.
풀이: [../answers/homework.md](../answers/homework.md)

## 준비

```sh
git clone https://github.com/remzi-arpacidusseau/ostep-homework
cd ostep-homework/vm-freespace     # 폴더 이름은 레포에서 확인할 것
python3 malloc.py -h
```

- 시뮬레이터는 문제를 내고, `-c` 를 붙이면 답을 보여 준다. **먼저 손으로 풀고 `-c` 로 채점**한다.
- 레포의 질문 번호·옵션은 이 PDF(v0.91)와 조금 다를 수 있다.

## 13장 — Address Spaces

v0.91 PDF 의 13장에는 Homework 절이 없다. 최신판 13장에는 `free`, `pmap` 명령과 메모리를 계속 건드리는 작은 프로그램(`memory-user.c`)으로 주소 공간을 관찰하는 과제가 있다(최신판 PDF 에서 확인할 것). macOS 에서는 대신 다음을 쓴다.

```sh
cc -Wall -o /tmp/address_space ../examples/c/address_space.c && /tmp/address_space
vmmap $$ | head -40          # 현재 셸 프로세스의 가상 메모리 영역 (macOS 의 pmap 대응)
top -l 1 | head -12          # 전체 메모리 사용량 (free 대응)
```

1. `examples/c/address_space.c` 와 `examples/ex1-address-space` 를 여러 번 실행해 code / data / heap / stack 순서가 유지되는지, 절대 주소는 왜 매번 바뀌는지(ASLR) 확인하라.
2. `vmmap` 출력에서 `__TEXT`(code), `MALLOC`(heap), `Stack` 영역을 찾고, 1번에서 찍은 주소가 어느 영역에 드는지 맞춰 보라.

## 17장 — `malloc.py` (free-space 할당기 시뮬레이터)

```sh
python3 malloc.py -n 10 -H 0 -p BEST -s 0          # 문제만
python3 malloc.py -n 10 -H 0 -p BEST -s 0 -c       # 답 포함
python3 malloc.py -n 10 -H 0 -p FIRST -l ADDRSORT -C -s 0 -c
python3 malloc.py -A +20,+20,+20,-0,-2 -p FIRST -c  # 요청을 직접 지정 (형식은 README 에서 확인)
```

1. `-n 10 -H 0 -p BEST -s 0` 으로 무작위 alloc/free 를 만든다. 각 alloc()/free() 의 반환값과 매번의 free list 상태를 예측하라. 시간이 지나며 free list 는 어떻게 되나?
2. `-p WORST` 로 바꾸면 무엇이 달라지나?
3. `-p FIRST` 는? first fit 에서 빨라지는 것은?
4. free list 정렬 방식(`-l ADDRSORT`, `-l SIZESORT+`, `-l SIZESORT-`)이 정책별 탐색 시간에 어떤 영향을 주나?
5. 요청 수를 크게(`-n 1000`) 하면 큰 요청은 시간이 지나며 어떻게 되나? coalescing(`-C`) 유무로 결과와 free list 길이를 비교하라. 정렬 방식이 중요한가?
6. 할당 비율 `-P` 를 50 보다 크게, 100 가까이, 0 가까이 하면?
7. `-A` 로 요청을 직접 지정해 심하게 조각난 free space 를 만들어 보라. 정책·옵션별로 free list 모양이 어떻게 달라지나?

## 확장 과제 — Rust 로 시뮬레이터 일부 짜 보기

`examples/ex2-free-list` 를 `malloc.py` 처럼 만든다(std 만).

1. `Allocator` 에 `header: usize` 를 추가해 alloc 이 `size + header` 를 찾게 하고, 반환 주소는 header 뒤로 한다.
2. `-l SIZESORT+` 에 해당하는 크기 순 정렬 옵션을 추가하고, alloc 한 번에 살펴본 노드 수를 출력한다.
3. `ch19-advanced-features/ostep/examples/ex4-tlb-sim` 의 LCG 로 무작위 alloc/free 를 1000번 만들어 coalescing 유무별 free list 길이 변화를 표로 출력한다(Homework 5번).
4. 같은 시드의 `malloc.py -c` 출력과 정책·동점 규칙이 같은지 비교한다(규칙이 다르면 결과가 갈린다).
