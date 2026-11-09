# Homework 풀이 — OSTEP 13·17장
> 검증: python 시뮬레이터는 실행하지 않았다(손 계산, 시드별 답은 **`-c` 옵션으로 확인할 것**). `address_space.c` 는 실행함(clang, macOS arm64).

## 13장 (v0.91 에는 Homework 없음 — 대체 과제)

`examples/c/address_space.c` 실제 출력 두 번(clang, macOS arm64, Apple M4 Pro):
```
code  (main)    : 0x1047d3d28        | 0x102ed7d28
data  (global)  : 0x1047d8000        | 0x102edc000
heap  (1st)     : 0x13be06280        | 0x131606280
heap  (2nd)     : 0x13be06290        | 0x131606290
stack (outer)   : 0x16b62e784        | 0x16cf2a784
stack (inner)   : 0x16b62e744 (lower: stack grows down)
```
1. 순서는 항상 code < data < heap < stack. 절대 주소는 ASLR 로 매번 바뀌지만 **같은 영역 안의 상대 거리**(main 과 global 차이 0x42d8, heap 두 블록 차이 0x10, stack 두 변수 차이 0x40)는 같다. 프로그램이 보는 것은 모두 가상 주소다(13.4 ASIDE).
2. heap 두 블록이 16바이트 간격 = 16바이트 요청에 header 없이 딱 붙어 있다. macOS 의 작은 할당(tiny zone)은 크기별로 나뉜 영역에서 나오기 때문이다(17.4 segregated lists 와 같은 발상). glibc 라면 16바이트 header 때문에 간격이 32 가 된다.
3. 안쪽 함수의 지역 변수가 더 낮은 주소 → stack 은 아래로 자란다. OSTEP 그림 13.3 은 stack 을 주소 공간 아래쪽(높은 주소)에 두고 위로(낮은 주소로) 자라게 그렸다. 같은 얘기다.

## 17장 malloc.py

1. **`-p BEST -s 0`** — 무작위 요청 자체는 실행해야 안다. 손 풀이 절차: 매 `alloc(N)` 마다 free list 에서 N 이상인 chunk 중 가장 작은 것을 골라 앞부분 N 을 떼고(splitting), 딱 맞으면 노드를 지운다. `free(ptr)` 는 그 크기의 chunk 를 정렬 규칙(기본 ADDRSORT)대로 넣는다. coalescing 이 꺼져 있으므로(기본) 시간이 지날수록 **작은 조각이 늘어난다**(external fragmentation). (`-c` 로 확인할 것)
2. **WORST** — 매번 가장 큰 chunk 를 깎으므로 처음 큰 chunk 가 빠르게 잘게 쪼개진다. 큰 요청이 나중에 실패하기 쉽다(q02 의 worst fit 결과와 같은 경향). (`-c` 로 확인할 것)
3. **FIRST** — 결과는 정렬에 따라 다르지만 **탐색이 빨라진다**(맞는 chunk 를 찾으면 멈춤). 시뮬레이터가 탐색한 원소 수를 보여 주면 그 숫자가 BEST/WORST 보다 작다(옵션은 README 확인).
4. **정렬** — `SIZESORT+`(작은 순)이면 처음 맞는 chunk 가 곧 best → BEST 탐색이 FIRST 만큼 짧아질 수 있다. `SIZESORT-`(큰 순)면 맨 앞이 worst → WORST 가 한 번에 끝난다. `ADDRSORT` 는 coalescing 이 쉬운 대신 BEST/WORST 는 전체를 봐야 한다.
5. **`-n 1000`, `-C` 유무** — coalescing 이 없으면 free list 가 계속 길어지고 큰 요청이 점점 실패한다. `-C` 를 켜면 이웃 chunk 가 합쳐져 리스트가 짧게 유지되고 큰 요청도 성공한다. coalescing 은 주소 순서일 때 이웃 판정이 쉬우므로 `ADDRSORT` 에서 효과가 가장 확실하다(구현에 따라 다른 정렬에서는 이웃을 못 찾을 수 있다 — `-c` 로 확인할 것).
6. **`-P`** — 50 보다 크면 alloc 이 free 보다 많아져 heap 이 차고, 100 가까이면 결국 대부분 alloc 이 실패(-1)한다. 0 가까이면 free 할 것이 없어 free 요청이 거의 무의미하고, heap 은 거의 비어 있다.
7. **조각내기** — 예: `+10` 여러 번으로 heap 을 채우고 **하나 건너 하나씩** free 한다(`-0`, `-2`, `-4` ...). free 합계는 크지만 연속 공간이 10 뿐이라 `+20` 이 실패한다. 이때 `-C` 를 켜도 이웃이 사용 중이라 합쳐지지 않는다. BEST 는 이후 작은 요청을 그 구멍에 채우고, WORST 는 남은 큰 영역을 깎는 차이를 볼 수 있다. (`-A` 형식은 README 에서 확인)
