# OSTEP × Rust 19장 — 주소 변환, 페이징, TLB, 다단계 페이지 테이블

로드맵 2단계(메모리 가상화)의 마지막 묶음이다. 15·16장(스마트 포인터·패턴)에서 본 주소 공간·세그먼테이션 다음으로, 실제 하드웨어가 쓰는 페이징까지 간다. "직접 만들기"(raw pointer bump allocator / 연결 리스트)도 여기서 한다.

## 다룰 OSTEP 장

PDF 는 v0.91 기준이다(`Operating Systems - Three Easy Pieces.pdf`). 공식 무료 PDF 목차: https://pages.cs.wisc.edu/~remzi/OSTEP/

| 장 | 영문 제목 | PDF 쪽 | 장별 PDF |
|---|---|---|---|
| 15 | Mechanism: Address Translation | 152–165 | https://pages.cs.wisc.edu/~remzi/OSTEP/vm-mechanism.pdf |
| 18 | Paging: Introduction | 195–208 | https://pages.cs.wisc.edu/~remzi/OSTEP/vm-paging.pdf |
| 19 | Paging: Faster Translations (TLBs) | 209–225 | https://pages.cs.wisc.edu/~remzi/OSTEP/vm-tlbs.pdf |
| 20 | Paging: Smaller Tables | 226–240 | https://pages.cs.wisc.edu/~remzi/OSTEP/vm-smalltables.pdf |

장별 PDF 파일명이 바뀌었으면 목차 페이지에서 찾는다.

## 왜 Rust 19장과 묶나

- **raw pointer = 가상 주소 그 자체.** `*const T` 를 역참조하는 순간 CPU 는 MMU 로 주소를 번역하고, 범위 밖이면 fault 를 낸다. Rust 가 역참조만 `unsafe` 로 요구하는 이유가 OSTEP 이 말하는 protection 실패 지점과 같다.
- **unsafe 를 안전한 인터페이스로 감싸기 = OS 가 하는 일.** 커널은 물리 메모리를 날것으로 다루고(unsafe), 프로세스에는 보호된 주소 공간이라는 안전한 추상화를 준다. `split_at_mut` 이 같은 구조다. ex5·q05 에서 직접 해 본다.
- **newtype·연관 상수·함수 포인터**(19.3~19.5)는 커널 코드의 도구다. `struct VirtAddr(u32)` 로 VA/PA 혼동을 막고, `struct Pte(u64)` + `Pte::W` 로 비트 플래그를 묶고, `fn` 포인터로 TLB 교체 정책을 갈아 끼운다.
- xv6 포팅 마일스톤 4(Sv39 페이지 테이블)의 비트 연산을 미리 연습한다.

## 읽기 포인트

### 15장 Address Translation
- 15.1~15.2: 프로세스는 주소 0 에서 시작하는 연속 주소 공간을 가진다고 믿는다. 실제로는 물리 메모리 어딘가에 있다. 목표는 효율(efficiency)·통제(control)·유연성(flexibility).
- 15.3 **dynamic relocation (base and bounds)**: `PA = VA + base`, `VA < bounds` 검사. 하드웨어 레지스터 두 개, MMU 의 시작. static relocation(loader 가 주소를 고쳐 쓰기)은 보호를 못 한다.
- 15.4 하드웨어 요구: kernel/user mode, base/bounds 레지스터, 이를 바꾸는 privileged 명령, 범위 밖 접근 시 exception.
- 15.5 OS 의 일: 프로세스 생성 때 free list 에서 공간 찾기, 종료 때 반납, context switch 때 base/bounds 를 PCB 에 저장·복원, 주소 공간 옮기기. 한계: 스택과 힙 사이 빈 공간도 통째로 잡는다(internal fragmentation) → 16장 segmentation.

### 18장 Paging: Introduction
- 18.1 주소 공간을 고정 크기 **page**, 물리 메모리를 **page frame** 으로 자른다. VA = **VPN + offset**. 번역은 VPN → PFN 만 바꾸고 offset 은 그대로 붙인다(그림 18.3: VA 21 → PA 117).
- 18.2 32비트·4KB 페이지면 선형 page table 이 프로세스당 4MB. 그래서 MMU 안이 아니라 메모리에 둔다.
- 18.3 **PTE** 비트: valid, protection(r/w/x), present, dirty, accessed(reference). valid 비트가 sparse 주소 공간을 싸게 만든다. x86 PTE 그림 18.5.
- 18.4 page table base register + `VPN_MASK`/`SHIFT` 로 PTE 주소 계산(그림 18.6). 메모리 접근마다 PTE 를 읽는 추가 참조 → 너무 느리다.
- 18.5 memory trace: 루프 한 바퀴에 명령 fetch 4번 + 데이터 1번 + 각각의 PTE 참조 5번 = 10번.

### 19장 TLBs
- 19.1 **TLB** = MMU 안의 주소 번역 캐시. hit 면 page table 을 안 본다(그림 19.1).
- 19.2 배열 예제(그림 19.2): 첫 회 hit rate 70%(**spatial locality**), 바로 다시 돌면 100%(**temporal locality**). 페이지가 클수록 miss 가 준다.
- 19.3 miss 처리 주체: hardware-managed(x86, page table 형식을 하드웨어가 안다) vs software-managed(MIPS 등 RISC, trap 핸들러가 처리. 핸들러 자신이 TLB miss 를 내지 않게 주의).
- 19.4 TLB 항목 = VPN, PFN, valid, protection, ASID, dirty… **fully associative**. TLB valid 비트와 PTE valid 비트는 뜻이 다르다.
- 19.5 context switch: flush 하거나 **ASID** 로 프로세스를 구분한다. 공유 페이지는 서로 다른 VPN 이 같은 PFN 을 가리킨다.
- 19.6 교체 정책: LRU 는 TLB 크기 n 에 n+1 페이지를 돌면 매번 miss, random 은 그런 코너 케이스가 없다.
- 19.7 MIPS R4000 TLB 항목(19비트 VPN, 24비트 PFN, G, 8비트 ASID). 19.8 **TLB coverage** 를 넘으면 급격히 느려진다(Culler's Law: RAM isn't always RAM).

### 20장 Smaller Tables
- 20.1 큰 페이지: 테이블은 작아지지만 internal fragmentation. 여러 페이지 크기 지원의 주목적은 TLB 압력 감소다.
- 20.2 paging + segments 혼합: 세그먼트마다 page table, bounds 로 크기 제한. 여전히 external fragmentation.
- 20.3 **multi-level page table**: 테이블을 페이지 단위로 자르고, 전부 invalid 인 조각은 할당하지 않는다. **page directory** 의 PDE(valid + PFN)가 조각 위치를 가리킨다. 쓰는 만큼만 공간이 든다. 대가는 TLB miss 때 참조가 단계 수만큼 늘어나는 것(time-space trade-off)과 복잡도.
  - 상세 예(그림 20.4·20.5): 16KB 주소 공간, 64바이트 페이지 → VPN 8비트 = PD index 4 + PT index 4. VA 0x3F80 → PA 0x0DC0.
  - 단계가 더 필요한 경우: 30비트 VA, 512바이트 페이지 → 7+7+7. 목표는 "모든 조각이 한 페이지에 들어간다".
  - 그림 20.6: TLB 조회 → miss 면 PDE → PTE → TLB insert → 명령 재실행.
- 20.4 inverted page table(물리 frame 당 항목 하나, 해시로 검색). 20.5 page table 자체를 swap.

### Sv39 미리 보기 (OSTEP 밖, xv6 포팅 마일스톤 4)
- 39비트 VA = VPN[2] 9 + VPN[1] 9 + VPN[0] 9 + offset 12. 4KB 페이지에 8바이트 PTE 512개 → 3단계.
- PTE: V R W X U G A D (bit 0~7), PPN (bit 10~53). R=W=X=0 이면 다음 단계를 가리키는 PTE.
- 최상위 테이블 위치는 `satp` 레지스터(OSTEP 의 PDBR). 자세한 코드는 ex2.

## 세션 진행안

### 세션 1 — 주소 변환과 선형 페이지 테이블 (OSTEP 15, 18 + Rust 19.1 원시 포인터, 19.3 newtype)
- 범위: OSTEP 15.3~15.5, 18.1~18.4. Rust 19.1 "원시 포인터 역참조", 19.3 "뉴타입 패턴".
- 설명: base/bounds → page/frame → VPN/offset → PTE 비트. raw pointer 역참조가 왜 unsafe 인지를 MMU fault 와 연결.
- 문제: q01(base-bounds·VPN 계산), q02(테이블 크기), q06(C PTE 버그 vs Rust), ex1·ex2 출력 예측.
- 피드백: 틀린 계산을 answers 와 비교하고 `내 풀이 기록` 칸을 채운다.
- 3줄 요약: 아래 칸.

### 세션 2 — TLB, 다단계 테이블, 직접 만들기 (OSTEP 19, 20 + Rust 19.1 안전한 추상화, 19.5 함수 포인터)
- 범위: OSTEP 19.1~19.6, 20.1~20.3. Rust 19.1 "안전하지 않은 코드 상에 안전한 추상화 만들기", 19.5 "함수 포인터".
- 설명: hit rate 계산 → TLB miss 비용 → 다단계 워크 → Sv39. bump allocator 로 unsafe 를 가두는 법.
- 문제: q03(TLB hit rate), q04(2단계 워크), q05(raw pointer free list 구현), ex4 의 LRU/RND 결과 예측.
- 피드백: tlb.c 를 직접 돌려 보고 결과가 왜 그림 19.5 와 다른지 토론(answers/homework.md).
- 3줄 요약: 아래 칸.

## 예제

Rust 예제는 폴더마다 cargo 패키지(std 만). 실행: `cd examples/<이름> && cargo run`.
Rust 예제는 이 Mac 에 Rust 가 없어 **실행하지 않았다**. 예상 출력은 손 계산(일부는 Python 으로 같은 알고리즘을 돌려 대조)이다.

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [ex1-translate](examples/ex1-translate/src/main.rs) | OSTEP 15.3 base and bounds 예(4KB 공간 @16KB), 그림 18.2 선형 페이지 테이블. `VirtAddr`/`PhysAddr` newtype | `cargo run` | `0 -> 16384`, `1024 -> 17408`, `3000 -> 19384`, `4400 -> fault: va 4400 >= bounds 4096`, `21 -> 117`, `0 -> 48`, `63 -> 47`, `64 -> fault: VPN 4 invalid` |
| [ex2-pte-sv39](examples/ex2-pte-sv39/src/main.rs) | 그림 18.5 x86 PTE 해독, **Sv39 미리 보기**: `struct Pte(u64)` 인코딩/디코딩, xv6 `PA2PTE`/`PTE2PA`/`PX` 대응, canonical 검사 | `cargo run` | `PFN=0x12 flags=[P R/W U/S A D]`, `pte=0x00000000200804c7 ppn=0x80201 flags=vrw---ad`, `pa=0x80201000 is_leaf=true`, branch `pte=0x0000000020000c01 ... flags=v-------` `is_leaf=false`, TRAMPOLINE `VPN[2]=255 VPN[1]=511 VPN[0]=511`, `0x0080001234` → `2 0 1 offset=0x234`, `0x8000000000 canonical=false` |
| [ex3-multilevel-walk](examples/ex3-multilevel-walk/src/main.rs) | 그림 20.5 2단계 워크를 `Vec<u32>` 물리 메모리 위에서 실행, PT 참조 수 세기, fault 종류를 enum 으로 | `cargo run` | `0x3f80 -> 0x0dc0 PT refs=2`, `0x0040 -> 0x05c0`, `0x0105 -> 0x1405`, `0x3fff -> 0x0b7f`, `0x0080 -> SEGFAULT (PTE[2] invalid) refs=2`, `0x2000 -> SEGFAULT (PDE[8] invalid) refs=1`, `0x0010 -> PROTECTION_FAULT (prot 101, want 010)`, `linear = 16 pages, two-level = 3 pages` |
| [ex4-tlb-sim](examples/ex4-tlb-sim/src/main.rs) | 그림 19.2 배열 접근, 2회차 temporal locality, flush(context switch), LRU vs random 교체(`fn` 포인터) | `cargo run` | `MHHMHHHMHH 70.0%`, `HHHHHHHHHH 100.0%`, flush 후 `70.0%`, LRU `MMMMMMMMMMMMMMM 0.0%`, RND `MMMMMMHHHMHMHHH 46.7%` |
| [ex5-bump-alloc](examples/ex5-bump-alloc/src/main.rs) | **직접 만들기**: raw pointer bump allocator. unsafe 를 `alloc`/`drop` 에 가두고 `&mut T` 를 돌려주는 안전한 인터페이스. 정렬 padding | `cargo run` | u8 offset 0, u16 offset 2, u64 offset 8, `[u32; 4]` offset 16, `used = 32 / 32`, `c = 43, d = [1, 1, 1, 9]`, `arena full`, 마지막 줄 주소는 실행마다 다름 |
| [c/tlb.c](examples/c/tlb.c) | OSTEP 19장 Homework 측정 프로그램. same-offset(원래 방식) vs spread(cache set 분산) | `cc -Wall -O2 -o /tmp/tlb examples/c/tlb.c && /tmp/tlb` | **환경 의존**. M4 Pro(16KB 페이지)에서: same-offset 은 16페이지부터 ~4–6ns(캐시 conflict 추정), spread 는 2048페이지까지 ~0.3ns, 4096부터 ~2.4ns. 실행함(clang, macOS). 전체 표는 answers/homework.md |

## 문제

| 문제 | 유형 | 난이도 | OSTEP | 정답 |
|---|---|---|---|---|
| [q01](problems/q01_base_bounds_and_vpn.md) | 계산 | ★☆☆ | 15.3, 18.1 | [answers/q01.md](answers/q01.md) |
| [q02](problems/q02_page_table_size.md) | 계산 | ★★☆ | 18.2, 20.1, 20.3 | [answers/q02.md](answers/q02.md) |
| [q03](problems/q03_tlb_hit_rate.md) | 계산 | ★★☆ | 19.2, 19.6 | [answers/q03.md](answers/q03.md) |
| [q04](problems/q04_multilevel_walk.md) | 계산 | ★★★ | 20.3 + Sv39 | [answers/q04.md](answers/q04.md) |
| [q05](problems/q05_free_list_raw.rs) | 구현(todo!) | ★★★ | 17, 18.1 + xv6 kalloc | [answers/q05.md](answers/q05.md) |
| [q06](problems/q06_c_pte_shift.c) | C 대응 | ★★☆ | 18.3 + Sv39 | [answers/q06.md](answers/q06.md) |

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
