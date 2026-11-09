# OSTEP × Rust 15장 — 주소 공간과 free-space 관리

로드맵 2단계(메모리 가상화)의 첫 묶음이다. `Box<T>` 가 값을 heap 에 놓는다는 말을 OS 쪽에서 본다: heap 은 주소 공간의 한 영역이고, 그 안의 빈 공간은 free list 로 관리된다.
이어지는 묶음: [ch18 ostep](../../ch18-patterns/ostep/README.md)(segmentation) → [ch19 ostep](../../ch19-advanced-features/ostep/README.md)(주소 변환, 페이징, TLB, raw pointer 직접 만들기).

## 다룰 OSTEP 장

PDF 는 v0.91 기준이다(`Operating Systems - Three Easy Pieces.pdf`). 공식 무료 PDF 목차: https://pages.cs.wisc.edu/~remzi/OSTEP/

| 장 | 영문 제목 | PDF 쪽 | 장별 PDF |
|---|---|---|---|
| 13 | The Abstraction: Address Spaces | 132–140 | https://pages.cs.wisc.edu/~remzi/OSTEP/vm-intro.pdf |
| 17 | Free-Space Management | 178–194 | https://pages.cs.wisc.edu/~remzi/OSTEP/vm-freespace.pdf |

장별 PDF 파일명이 바뀌었으면 목차 페이지에서 찾는다.

## 왜 Rust 15장과 묶나

- **`Box<T>` = heap 할당.** 13장의 주소 공간(code / heap / stack)에서 `Box` 값 자체(포인터)는 stack 에, 가리키는 데이터는 heap 에 있다. `{:p}` 로 찍으면 둘이 주소 공간의 반대편에 있는 게 보인다.
- **`Drop` = `free()`.** 17장의 할당기는 `free(ptr)` 가 정확히 한 번, 올바른 포인터로 불린다고 믿는다. Rust 는 소유권과 `Drop` 으로 그 믿음을 컴파일 시간에 보장한다.
- **`Option<Box<Node>>` 연결 리스트 = free list.** 15장의 재귀 타입(cons list)이 그대로 할당기의 free list 가 된다. 이 묶음의 free list 예제(ex2, q05)는 [ch19 q05 raw pointer free list](../../ch19-advanced-features/ostep/problems/q05_free_list_raw.rs)로 이어지는 **앞 단계**다. 여기서는 소유권만으로 안전하게 만들고, ch19 에서 같은 리스트를 `*mut Node` 로 다시 만들어 xv6 kalloc 에 가까워진다.

## 읽기 포인트

### 13장 Address Spaces
- 13.1~13.2 초기 시스템은 메모리에 프로그램 하나. multiprogramming·time sharing 으로 여러 프로세스가 메모리에 함께 있게 되면서 **protection** 이 문제가 된다. 프로세스를 통째로 디스크에 내렸다 올리는 방식은 너무 느리다.
- 13.3 **address space** = 실행 중인 프로그램이 보는 메모리. code(정적), heap(위에서 아래로 자람, `malloc`), stack(아래에서 위로 자람, 함수 호출·지역 변수). 둘을 양 끝에 두어 서로 반대로 자라게 한다(관례일 뿐). 프로그램이 0 번지에 있다고 믿어도 실제 물리 위치는 다르다 → **virtual address**.
- 13.4 VM 의 세 목표: **transparency**(프로그램이 가상화를 눈치채지 못함), **efficiency**(시간·공간 모두. 하드웨어 지원, TLB), **protection**(다른 프로세스·OS 메모리를 건드릴 수 없음 → **isolation**).
- 13.4 ASIDE "Every Address You See Is Virtual": `printf("%p")` 로 찍는 주소는 전부 가상 주소다.

### 17장 Free-Space Management
- 서두: 고정 크기 단위면 쉽다(페이징). 가변 크기면 **external fragmentation**: 빈 공간 합은 충분해도 연속 공간이 없어 실패.
- 17.1 가정: `malloc(size)`/`free(ptr)` 인터페이스(free 는 크기를 받지 않음), 한 번 준 메모리는 옮기지 않음(compaction 불가), 관리 영역은 고정 크기 연속 영역. internal fragmentation 도 있지만 주로 external 을 다룬다.
- 17.2 **splitting**(요청보다 큰 chunk 를 둘로 나눔), **coalescing**(free 할 때 이웃 빈 chunk 와 합침).
- 17.2 **header**: 반환 포인터 바로 앞에 `size`, `magic` 을 둔다. `free` 는 `ptr - sizeof(header)` 로 크기를 안다. 그래서 N 바이트 요청에 N + header 를 찾는다.
- 17.2 **embedded free list**: 할당기 안에서는 `malloc` 을 쓸 수 없으므로 free list 노드(`size`, `next`)를 빈 공간 안에 직접 써 넣는다(그림 17.3~17.7). heap 이 모자라면 `sbrk` 로 키운다.
- 17.3 정책: **best fit**(가장 작은 맞는 chunk, 전체 탐색, 작은 조각이 남기 쉬움), **worst fit**(가장 큰 chunk, 연구상 성능 나쁨), **first fit**(처음 맞는 chunk, 빠름, 리스트 앞쪽이 지저분해짐 → address-ordered 유지가 도움), **next fit**(마지막 위치부터 탐색).
- 17.4 **segregated lists**(자주 쓰는 크기 전용 리스트, slab allocator), **buddy allocation**(2의 거듭제곱으로 쪼개고, buddy 주소가 비트 하나 차이라 coalescing 이 쉬움, 대신 internal fragmentation), 트리 기반·멀티프로세서용 할당기.

## 세션 진행안

### 세션 1 — 주소 공간과 Box (OSTEP 13 + Rust 15.1 Box, 15.3 Drop)
- 범위: OSTEP 13.3~13.4. Rust 15.1 "`Box<T>`를 사용하여 힙에 있는 데이터 가리키기", 15.3 "`Drop` 트레이트".
- 설명: code/heap/stack 배치, 가상 주소, 세 목표. `Box` 의 stack 쪽 포인터와 heap 쪽 데이터.
- 문제: ex1 과 `c/address_space.c` 출력 예측(어느 주소가 더 큰가), q04(C 에서 블록 안쪽을 free → Rust 는 왜 못 하나).
- 피드백: 실제 실행 결과와 비교. `내 풀이 기록` 칸을 채운다.
- 3줄 요약: 아래 칸.

### 세션 2 — free list 할당기 (OSTEP 17 + Rust 15.1 재귀 타입)
- 범위: OSTEP 17.2~17.4. Rust 15.1 "박스로 재귀적 타입 가능하게 하기".
- 설명: splitting/coalescing → header → embedded free list → 정책 → buddy.
- 문제: q01(header 계산), q02(fit 정책), q03(buddy), q05(`Option<Box<Node>>` coalesce 구현).
- 피드백: ex2 출력과 q05 assert 로 채점. ch19 q05 로 넘어가기 전에 "누가 노드를 소유하나"를 말로 설명할 수 있는지 확인.
- 3줄 요약: 아래 칸.

## 예제

Rust 예제는 폴더마다 cargo 패키지(std 만). 실행: `cd examples/<이름> && cargo run`.
Rust 예제는 이 Mac 에 Rust 가 없어 **실행하지 않았다**. 예상 출력은 손 계산이다.

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [ex1-address-space](examples/ex1-address-space/src/main.rs) | 13.4 ASIDE 의 Rust 판: fn 포인터(code), `static`(data), `Box`(heap), 지역 변수(stack) 주소를 `{:p}` 로 찍기. `Box` 를 move 해도 heap 주소는 그대로 | `cargo run` | 주소는 실행마다 다름. 순서는 code < data < heap < stack 예상(macOS arm64 C 판 결과 기준). `stack (inner)` 줄에 `lower: stack grows down`(debug 빌드), 마지막 줄 `heap address unchanged = true` |
| [ex2-free-list](examples/ex2-free-list/src/main.rs) | 17.2 splitting·coalescing, 17.3 best/worst/first fit. `Option<Box<Node>>` 주소 순서 free list, `[start, size]` 범위만 관리. ch19 q05 의 앞 단계 | `cargo run` | `alloc(1) = Some(0), list = [1,9] -> [20,10]` / coalesce=false: `[0,10] -> [20,10]`, `alloc(15) = None`, `[0,10] -> [10,10] -> [20,10]`, `alloc(20) = None` / coalesce=true: 마지막이 `[0,30]`, `alloc(20) = Some(0)` / `Best alloc(15) = Some(60), list = [0,10] -> [20,30] -> [75,5]`, `Worst`·`First` 는 `Some(20)`, `[0,10] -> [35,15] -> [60,20]` / `error: free(7): not an allocated address` |
| [c/address_space.c](examples/c/address_space.c) | 13.4 ASIDE 와 같은 개념의 자체 C 예제. code/data/heap/stack 주소와 stack 성장 방향 | `cc -Wall -o /tmp/as examples/c/address_space.c && /tmp/as` | 실행함(clang, macOS arm64). 예: `code 0x1047d3d28`, `data 0x1047d8000`, `heap 0x13be06280`, `heap 0x13be06290`, `stack 0x16b62e784`, `stack 0x16b62e744 (lower: stack grows down)`. 주소는 ASLR 로 매번 다름 |

## 문제

| 문제 | 유형 | 난이도 | OSTEP | 정답 |
|---|---|---|---|---|
| [q01](problems/q01_header_split.md) | 계산 | ★★☆ | 17.2 header, embedded free list | [answers/q01.md](answers/q01.md) |
| [q02](problems/q02_fit_policies.md) | 계산 | ★★☆ | 17.3 best/worst/first fit | [answers/q02.md](answers/q02.md) |
| [q03](problems/q03_buddy.md) | 계산 | ★★★ | 17.4 buddy | [answers/q03.md](answers/q03.md) |
| [q04](problems/q04_c_free_interior.c) | C 대응 | ★★☆ | 17.2 header, magic | [answers/q04.md](answers/q04.md) |
| [q05](problems/q05_free_list_box.rs) | 구현(todo!) | ★★☆ | 17.2 coalescing → ch19 q05 로 이어짐 | [answers/q05.md](answers/q05.md) |

Homework 안내: [homework/README.md](homework/README.md), 풀이: [answers/homework.md](answers/homework.md)

## 3줄 요약

### 세션 1
1.
2.
3.

### 세션 2
1.
2.
3.
