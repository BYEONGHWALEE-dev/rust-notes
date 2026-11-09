# OSTEP × Rust 18장 — 세그먼테이션

로드맵 2단계(메모리 가상화)의 두 번째 묶음이다. 앞 묶음 [ch15 ostep](../../ch15-smart-pointers/ostep/README.md)(주소 공간, free list) → 이 묶음(segmentation) → [ch19 ostep](../../ch19-advanced-features/ostep/README.md)(base and bounds 복습, 페이징, TLB, 다단계 페이지 테이블).
OSTEP 순서로는 15장(base and bounds)이 16장보다 먼저다. base/bounds 한 쌍이 무엇인지 모르면 ch19 ostep 의 "15장 읽기 포인트"를 먼저 본다.

## 다룰 OSTEP 장

PDF 는 v0.91 기준이다(`Operating Systems - Three Easy Pieces.pdf`). 공식 무료 PDF 목차: https://pages.cs.wisc.edu/~remzi/OSTEP/

| 장 | 영문 제목 | PDF 쪽 | 장별 PDF |
|---|---|---|---|
| 16 | Segmentation | 166–177 | https://pages.cs.wisc.edu/~remzi/OSTEP/vm-segmentation.pdf |

장별 PDF 파일명이 바뀌었으면 목차 페이지에서 찾는다.

## 왜 Rust 18장과 묶나

- 세그먼트 선택은 "VA 상위 비트 값에 따라 갈래를 나누기"다. `match (va >> 12) & 0b11 { 0b00 => code, 0b01 => heap, 0b11 => stack, seg @ 0b10 => fault }` 가 하드웨어 의사 코드와 그대로 대응한다.
- bounds 검사(`offset < size`, 음수 방향이면 `|offset| <= size`)는 **매치 가드**, 권한 검사는 `(Access::Write, Prot { write: true, .. })` 같은 **구조체 해체 + `|` 다중 패턴**으로 자연스럽게 쓰인다.
- **exhaustiveness**: Rust 는 "쓰지 않는 세그먼트 10" 같은 빠진 경우를 컴파일 에러로 알려 준다. C 의 switch 는 조용히 지나간다(q03).

## 읽기 포인트

- 서두: base/bounds 한 쌍으로는 stack 과 heap 사이의 빈 공간까지 물리 메모리를 차지한다. 큰(sparse) 주소 공간을 어떻게 지원하나?
- 16.1 **segment** = 주소 공간의 연속된 논리 구간(code, heap, stack). 세그먼트마다 base/bounds 쌍을 두어 따로 배치한다(그림 16.2·16.3). 예: code base 32KB 에 VA 100 → 32868. heap VA 4200 → heap 안 offset 104 → 34KB + 104 = 34920. 그냥 base 를 더하면 틀린다(offset 부터 구해야 함).
- 16.2 ASIDE: **segmentation fault** 라는 이름의 유래. 세그먼트가 없는 기계에서도 이름은 남았다.
- 16.2 세그먼트 판별: **explicit approach**(VA 상위 비트, VAX/VMS. 14비트 VA 에서 `SEG_MASK = 0x3000`, `SEG_SHIFT = 12`, `OFFSET_MASK = 0xFFF`), **implicit approach**(주소를 만든 방식: PC 면 code, stack/base pointer 면 stack). 세 세그먼트에 2비트를 쓰면 1/4 이 놀아서 code+heap 을 합치고 1비트만 쓰기도 한다.
- 16.3 **stack 은 음수 방향으로 자란다**: 세그먼트마다 성장 방향 비트(그림 16.4). VA 15KB → offset 3KB − 최대 크기 4KB = −1KB → base 28KB − 1KB = 27KB. bounds 는 음수 offset 의 절댓값으로 검사.
- 16.4 **protection bits**(r/w/x, 그림 16.5): code 를 read-execute 로 두면 여러 프로세스가 같은 물리 code 세그먼트를 **공유**할 수 있다. 권한 위반 접근은 exception.
- 16.5 coarse-grained(세그먼트 몇 개) vs fine-grained(수천 개, 메모리의 **segment table**, Multics·Burroughs B5000).
- 16.6 OS 의 일: context switch 때 세그먼트 레지스터 저장·복원, 세그먼트 크기 변경(sbrk), 그리고 가장 큰 문제인 **external fragmentation**(그림 16.6: 24KB 가 비어도 20KB 요청 실패). 해결책 **compaction**(비쌈) 또는 free-list 알고리즘(best/worst/first fit, buddy → ch15 ostep 의 17장). TIP: 해결책이 1000 개면 좋은 해결책은 없다 → 가변 크기 할당을 아예 피하자(페이징).
- 16.7 요약: 세그먼테이션은 빠르고 sparse 주소 공간과 code 공유를 지원한다. 하지만 external fragmentation, 그리고 "큰데 듬성듬성 쓰는 heap" 은 여전히 통째로 메모리에 있어야 한다는 한계 → 18장 페이징.

## 세션 진행안

### 세션 1 — 세그먼트 변환과 패턴 (OSTEP 16.1~16.4 + Rust 18.3 패턴 문법)
- 범위: OSTEP 16.1~16.4. Rust 18.1 "패턴이 사용될 수 있는 모든 곳", 18.2 "반박 가능성", 18.3 "패턴 문법"(범위, 해체, 매치 가드, `@` 바인딩).
- 설명: 세그먼트 선택 비트 → offset → 음수 방향 → 보호 비트. 각 단계를 어떤 패턴으로 쓰는지 ex1 로 확인.
- 문제: q01(그림 16.5 계산), q03(exhaustiveness), q04(가드·@ 출력 예측), `c/protection.c` 결과 예측(어떤 signal 로 죽나).
- 피드백: answers 와 비교하고 `내 풀이 기록` 칸을 채운다.
- 3줄 요약: 아래 칸.

### 세션 2 — fragmentation 과 시뮬레이터 (OSTEP 16.5~16.7 + Homework)
- 범위: OSTEP 16.5~16.7, Homework.
- 설명: external fragmentation, compaction 비용, 왜 페이징으로 가는가.
- 문제: q02(segmentation.py 식 계산), q05(2-세그먼트 MMU 구현), ex2 출력 예측, Homework 1~5.
- 피드백: q05 의 assert 와 segmentation.py `-c` 로 채점.
- 3줄 요약: 아래 칸.

## 예제

Rust 예제는 폴더마다 cargo 패키지(std 만). 실행: `cd examples/<이름> && cargo run`.
Rust 예제는 이 Mac 에 Rust 가 없어 **실행하지 않았다**. 예상 출력은 손 계산이다.

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [ex1-segment-translate](examples/ex1-segment-translate/src/main.rs) | 그림 16.5 설정의 세그먼트 MMU. 상위 2비트 `match` + `seg @ 0b10`, 음수 방향 stack, 가드로 bounds, 구조체 해체 + `\|` 로 protection | `cargo run` | `va 100 Exec -> pa 32868`, `4200 Read -> pa 34920`, `7168 -> SEGFAULT (heap offset 3072 out of bounds)`, `15360 Write -> pa 27648`, `0x3800 -> pa 26624`, `0x37ff -> SEGFAULT (stack offset -2049 out of bounds)`, `0x3fff -> pa 28671`, `0x2000 -> SEGFAULT (segment 10 unused)`, `100 Write -> PROTECTION_FAULT (Write on code)` |
| [ex2-compaction](examples/ex2-compaction/src/main.rs) | 16.6 external fragmentation(빈 24KB 가 8KB 씩 세 조각 → 20KB 실패)과 compaction(세그먼트 이동 + base 갱신). 슬라이스 패턴, for 해체, 클로저 매개변수 패턴 | `cargo run` | `before : 3 holes, first at 16KB, last at 48KB, total 24KB, largest 8KB`, `alloc 20KB first fit -> None`, `move A: 24KB -> 16KB` (B 40→24, C 56→32), `after compaction (copied 24KB): 1 hole: 24KB at 40KB`, `alloc 20KB first fit -> base 40KB`, `final : 1 hole: 4KB at 60KB` |
| [c/protection.c](examples/c/protection.c) | 16.2 segmentation fault, 16.4 protection bits. 자식 프로세스에서 문자열 리터럴 쓰기, code 쓰기, NULL 읽기를 하고 부모가 signal 확인 | `cc -Wall -o /tmp/prot examples/c/protection.c && /tmp/prot` | 실행함(clang, macOS arm64): `write string literal: killed by signal 10 (Bus error: 10)`, `write code: signal 10 (Bus error)`, `read NULL: signal 11 (Segmentation fault: 11)`. Linux x86-64 에서는 셋 다 SIGSEGV 가 흔하다(UB, 환경 의존) |

## 문제

| 문제 | 유형 | 난이도 | OSTEP | 정답 |
|---|---|---|---|---|
| [q01](problems/q01_segment_translate.md) | 계산 | ★★☆ | 16.1~16.4 그림 16.5 | [answers/q01.md](answers/q01.md) |
| [q02](problems/q02_segmentation_py.md) | 계산 | ★★☆ | 16 Homework 모델 | [answers/q02.md](answers/q02.md) |
| [q03](problems/q03_match_exhaustive.rs) | 컴파일될까? | ★☆☆ | 16.2 세그먼트 선택 | [answers/q03.md](answers/q03.md) |
| [q04](problems/q04_guard_binding.rs) | 출력 예측 | ★★☆ | 16.1~16.3 | [answers/q04.md](answers/q04.md) |
| [q05](problems/q05_two_segment_mmu.rs) | 구현(todo!) | ★★☆ | 16.3 음수 방향 | [answers/q05.md](answers/q05.md) |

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
