# Homework 풀이 — OSTEP 15·18·19·20장
> 검증: python 시뮬레이터는 실행하지 않았다(손 계산, 시드별 답은 **`-c` 옵션으로 확인할 것**). `tlb.c` 는 실행함(clang, macOS arm64, Apple M4 Pro).

## 15장 relocation.py

1. **시드 1·2·3** — 실행 전에는 VA 가 무엇인지 모르므로 방법만 적는다. 각 VA 에 대해 `VA < limit` 이면 `PA = base + VA`, 아니면 `SEGMENTATION VIOLATION`. (`-c` 로 확인할 것)
2. **`-s 0 -n 10` 의 bounds** — 출력된 VA 10개 중 최댓값을 `max` 라 하면 `-l max+1` 이상이면 된다. bounds 는 "크기"이므로 `VA == bounds` 도 fault 이다. 같은 시드면 VA 목록은 같으니 `-l` 을 바꿔 `-c` 로 확인한다. (`-c` 로 확인할 것)
3. **`-s 1 -n 10 -l 100` 의 최대 base** — 주소 공간 [base, base+100) 이 물리 메모리 [0, psize) 안에 들어와야 하므로 `base_max = psize − 100`. 기본 물리 메모리가 16KB 라면 16384 − 100 = **16284**. (기본값은 레포 README 로 확인할 것)
4. **큰 `-a`, `-p`** — 계산 방식은 같다. 물리 메모리가 주소 공간보다 충분히 커야 base 를 고를 여지가 생긴다.
5. **valid 비율** — VA 가 [0, asize) 에서 고르게 뽑히면 valid 비율 ≈ **limit / asize** (limit ≤ asize). 그래프는 원점에서 (asize, 1) 까지 가는 직선에 가깝고, 시드가 많을수록 직선에 붙는다.

## 18장 paging-linear-translate.py

1. **테이블 크기** — PTE 수 = asize / pagesize. `-a` 1m→2m→4m 이면 1024→2048→4096 개(2배씩), `-P` 1k→2k→4k 이면 1024→512→256 개(절반씩). 큰 페이지는 테이블을 줄이지만 internal fragmentation 으로 메모리를 버린다(q02 3번 표).
2. **`-u` 0..100** — `-P 1k -a 16k` 면 PTE 16개. `-u 0` 은 모든 PTE 가 invalid 라 모든 접근이 fault. `-u` 가 커질수록 valid PTE 가 늘어 번역 성공이 많아진다. 각 VA 는 `VPN = VA >> 10`, `offset = VA & 0x3FF`, `PA = (PFN << 10) | offset`. (`-c` 로 확인할 것)
3. **비현실적 설정** — `-P 8 -a 32 -p 1024`: 8바이트 페이지, 페이지 4장짜리 주소 공간. PTE 하나(4B)가 페이지 절반 크기라서 관리 비용이 데이터만큼 든다. `-P 1m -a 256m -p 512m`: 1MB 페이지는 작은 할당에도 1MB 를 써서 internal fragmentation 이 크다(일반 페이지로는 비현실적. huge page 는 특수 용도). `-P 8k -a 32k -p 1m` 은 크기만 작을 뿐 비율은 그럴듯하다.
4. **한계** — 주소 공간이 물리 메모리보다 크면 시뮬레이터가 에러로 거절한다(이 시뮬레이터는 모든 페이지가 메모리에 있다고 가정하기 때문. swapping 은 21장). 페이지 크기가 2의 거듭제곱이 아니거나 주소 공간이 페이지 크기의 배수가 아니어도 막힌다. (정확한 메시지는 실행해서 확인할 것)

## 19장 tlb.c (실행함)

`examples/c/tlb.c` 를 `cc -Wall -O2` 로 빌드해 실행한 결과. **환경 의존**: 같은 기계에서도 전원 상태·백그라운드 부하·코어 종류(P/E core)에 따라 달라진다.

```
page size = 16384 bytes
   pages  same-offset       spread
       1         0.62         0.44
       2         0.29         0.28
       4         0.24         0.24
       8         0.29         0.26
      16         4.03         0.27
      32         6.70         0.26
      64         6.00         0.25
     128         5.04         0.28
     256         5.97         0.31
     512         6.18         0.30
    1024         5.72         0.31
    2048         6.09         0.38
    4096         6.23         2.37
    8192         5.79         2.45
```

읽는 법(해석은 추정이다):
- **same-offset**(OSTEP 원래 방식, 매 페이지 offset 0)은 8 → 16 페이지에서 0.3ns → 4ns 로 뛴다. 그림 19.5 와 비슷해 보이지만, 이 기계는 페이지가 16KB 라서 모든 접근 주소의 하위 14비트가 같다. 그러면 L1 data cache 의 같은 set 에 몰려 associativity 를 넘는 순간 conflict miss 가 난다. **TLB 가 아니라 캐시를 잰 것일 가능성이 크다.**
- **spread**(페이지마다 64바이트씩 offset 을 밀어 set 을 흩뜨림)는 2048 페이지까지 평평하고 4096 에서 약 2.4ns 로 뛴다. 2048 × 16KB = 32MB 범위다. 1단계 TLB 를 넘는 지점(수백 페이지)에서는 눈에 띄는 점프가 없는데, 서로 독립인 접근들이 out-of-order 실행으로 겹쳐 2단계 TLB hit 비용이 가려진 것으로 보인다. 4096 부근 점프는 2단계 TLB 범위를 넘어 page walk 가 시작된 것으로 추정한다(Apple 이 TLB 크기를 공개하지 않아 확인 못 함).
- 교훈: 측정 대상(TLB)만 바꾸고 나머지(캐시 set, 메모리 병렬성)는 고정해야 한다. 더 정확히 하려면 포인터 추적(pointer chasing: 다음 주소를 이전 load 결과로 정하기)으로 접근끼리 의존성을 만들어 지연(latency)을 잰다.

질문별:
1. `gettimeofday` 는 마이크로초 단위다. 한 번 접근이 1ns 미만이므로 수백만 번 이상 반복해야 한다. tlb.c 는 `clock_gettime(CLOCK_MONOTONIC_RAW)`(나노초 단위)를 쓰고, 측정마다 총 접근 수를 약 2^26 번으로 맞췄다. sweep 한 번(두 방식 합쳐)이 약 5초 걸렸다.
2. 위 코드.
3. 반복 수: 위처럼 측정 하나가 수십 ms 이상이면 두 번 돌려도 값이 대체로 ±0.5ns 안에서 비슷했다(같은 sweep 을 여러 번 실행해 비교함). 스크립트 대신 tlb.c 안에서 2배씩 sweep 한다.
4. 그래프: x 축 log2(pages), y 축 ns/access. 계단(점프)이 눈으로 바로 보이기 때문에 표보다 해석이 쉽다.
5. 결과를 쓴다: 루프 뒤에 배열 합을 계산해 기대값(`npages * trials`)과 비교한다. `volatile` 을 쓰는 방법도 있지만 접근마다 강제 load/store 가 생겨 측정이 달라진다.
6. Linux 는 `sched_setaffinity()` 나 `taskset -c 0 ./tlb`. **macOS 에는 pinning API 가 없다**(thread affinity tag 는 힌트일 뿐). 안 하면 다른 코어로 옮겨질 때 그 코어의 TLB 가 비어 있어 miss 가 섞이고, P/E core 가 섞인 Apple Silicon 은 코어 종류에 따라 속도도 다르다.
7. 첫 접근은 page fault + demand zeroing 비용(마이크로초 단위)이 든다. tlb.c 는 측정 전에 모든 페이지를 한 번씩 써서 미리 매핑했다(`calloc` 만으로는 실제 매핑이 지연될 수 있다).

## 20장 paging-multilevel-translate.py

1. **레지스터 수** — 2단계도 3단계도 **1개**(최상위 page directory 의 물리 주소, PDBR). 아래 단계 위치는 PDE 안의 PFN 이 알려 준다. x86 은 CR3, RISC-V 는 `satp`.
2. **시드 0·1·2** — 손 계산 절차(README 설정 기준: VA 15비트 = PD 5 + PT 5 + offset 5, 엔트리 1바이트, 최상위 비트가 valid):
   1. `pd = VA >> 10`, `pt = (VA >> 5) & 0x1F`, `off = VA & 0x1F`
   2. PDE = `page[PDBR]` 의 `pd` 번째 바이트. 최상위 비트(0x80)가 0 이면 fault, 아니면 `PFN = PDE & 0x7F`
   3. PTE = `page[PFN]` 의 `pt` 번째 바이트. valid 확인 후 `PA = ((PTE & 0x7F) << 5) | off`
   4. 값 = `page[PA >> 5]` 의 `off` 번째 바이트

   메모리 참조는 성공하면 **PDE 1 + PTE 1 + 데이터 1 = 3번**, PDE 가 invalid 면 1번에서 끝. 각 시드의 VA 별 답은 **`-c` 옵션으로 확인할 것**.
3. **캐시** — page directory 는 작고 매번 참조되므로 대부분 cache hit. PT 페이지도 가까운 VPN 들의 PTE 가 같은 cache line 에 있어 지역성이 있는 프로그램이면 hit 가 많다. 반대로 넓은 주소 공간을 무작위로 건드리면 TLB miss 와 cache miss 가 겹쳐 page walk 마다 메모리까지 간다. 그래서 실제 CPU 는 page walk 전용 캐시(page walk cache)를 두기도 한다.
