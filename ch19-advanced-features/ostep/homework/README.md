# OSTEP 15·18·19·20장 Homework 안내

원문 질문을 옮기지 않고 요지만 적는다. 정확한 문구는 각 장 PDF 의 Homework 절을 본다.
풀이: [../answers/homework.md](../answers/homework.md)

## 준비

```sh
git clone https://github.com/remzi-arpacidusseau/ostep-homework
cd ostep-homework
ls    # 아래 폴더 이름은 레포에서 확인할 것 (vm-mechanism, vm-paging, vm-smalltables 등)
```

- 각 폴더에 README 가 있다. 옵션 기본값(주소 공간 크기, 물리 메모리 크기 등)은 README 나 `-h` 로 확인한다.
- 시뮬레이터는 문제를 내고, `-c` 를 붙이면 답을 보여 준다. **먼저 손으로 풀고 `-c` 로 채점**한다.
- 레포의 질문 번호·문구는 이 PDF(v0.91)와 조금 다를 수 있다.

## 15장 — `relocation.py` (base and bounds)

폴더: `vm-mechanism` (레포에서 확인)

```sh
python3 relocation.py -s 1           # 문제만
python3 relocation.py -s 1 -c        # 답 포함
python3 relocation.py -s 0 -n 10 -l 930 -c
```

1. 시드 1, 2, 3 으로 돌려서 각 VA 가 bounds 안인지 판정하고, 안이면 PA 를 구하라.
2. `-s 0 -n 10` 에서 생성된 VA 가 전부 bounds 안에 들어오려면 `-l`(bounds) 을 얼마로 해야 하나?
3. `-s 1 -n 10 -l 100` 에서 주소 공간 전체가 물리 메모리에 들어가도록 할 수 있는 base 의 최댓값은?
4. 주소 공간(`-a`)과 물리 메모리(`-p`)를 키워서 같은 실험을 해 보라.
5. bounds 값에 따라 무작위 VA 중 valid 한 비율이 어떻게 바뀌나? 여러 시드로 그래프를 그려 보라.

## 18장 — `paging-linear-translate.py` (선형 페이지 테이블)

폴더: `vm-paging` (레포에서 확인)

```sh
python3 paging-linear-translate.py -P 1k -a 1m -p 512m -v -n 0
python3 paging-linear-translate.py -P 1k -a 16k -p 32k -v -u 25 -c
```

1. 주소 공간이 커질 때, 페이지가 커질 때 선형 페이지 테이블 크기는 어떻게 바뀌나? 실행 전에 예측하라. 왜 무조건 큰 페이지를 쓰면 안 되나?
2. `-u`(주소 공간 중 할당된 비율)를 0, 25, 50, 75, 100 으로 바꾸며 번역해 보라.
3. 할당 비율이 커지면 무엇이 달라지나? 몇 가지 극단적인 설정(`-P 8 -a 32 -p 1024` 등) 중 비현실적인 것은 무엇이고 왜인가?
4. 시뮬레이터가 동작하지 않는 한계를 찾아보라. 주소 공간이 물리 메모리보다 크면?

## 19장 — `tlb.c` 측정 (시뮬레이터 없음, 직접 작성)

이 저장소의 구현: [../examples/c/tlb.c](../examples/c/tlb.c)

```sh
B=/tmp/tlb-build && mkdir -p $B           # 바이너리는 저장소 밖에 둔다
cc -Wall -O2 -o $B/tlb ../examples/c/tlb.c
$B/tlb                # 1..8192 페이지 sweep
$B/tlb 16 1000000     # 페이지 16개, 100만 번 반복
```

1. `gettimeofday()` 같은 타이머의 정밀도는? 정확히 재려면 연산이 얼마나 오래 걸려야 하나?
2. 접근할 페이지 수와 반복 횟수를 입력받아 페이지 1개 접근 비용을 재는 `tlb.c` 를 작성하라.
3. 페이지 수를 1 부터 수천까지 2배씩 늘리며 돌리는 스크립트를 써라. 믿을 만한 값을 얻으려면 반복이 몇 번 필요하나?
4. 결과를 그래프로 그려라(OSTEP 그림 19.5 처럼).
5. 컴파일러 최적화가 루프를 지우지 못하게 하려면?
6. CPU 가 여러 개일 때 한 CPU 에 고정(pinning)하려면? 안 하면 어떻게 되나?
7. 배열을 초기화하지 않으면 첫 접근(demand zeroing 등)이 측정을 어떻게 왜곡하나? 어떻게 상쇄하나?

## 20장 — `paging-multilevel-translate.py` (다단계 페이지 테이블)

폴더: `vm-smalltables` (레포에서 확인)

```sh
python3 paging-multilevel-translate.py -s 0
python3 paging-multilevel-translate.py -s 0 -c
```

1. 선형 테이블은 레지스터 하나로 위치를 안다. 2단계, 3단계 테이블에는 레지스터가 몇 개 필요한가?
2. 시드 0, 1, 2 로 번역해 보고 `-c` 로 확인하라. 번역 한 번에 메모리 참조가 몇 번 필요한가?
3. 캐시를 생각하면 페이지 테이블 참조는 캐시 hit 가 많을까, miss 가 많을까?

시뮬레이터 설정(README 기준, 레포에서 확인): 32바이트 페이지, 32KB 주소 공간(VA 15비트 = PD index 5 + PT index 5 + offset 5), 물리 메모리 128 페이지(4KB), PDE/PTE 는 1바이트(valid 1비트 + PFN 7비트). 메모리 덤프가 `page N: xx xx ...` 형태로 나오고 PDBR 이 주어진다.

## 확장 과제 — Rust 로 시뮬레이터 일부 짜 보기

`relocation.py` 의 핵심을 Rust 로 다시 만든다. 외부 crate 없이 std 만 쓴다.

1. `examples/ex4-tlb-sim` 의 LCG 를 가져와 `[0, asize)` 범위의 무작위 VA `n` 개를 만든다.
2. `examples/ex1-translate` 의 `BaseBounds::translate` 로 각 VA 를 번역하고 `VA 0x... (decimal: ...) --> VALID: 0x... / SEGMENTATION VIOLATION` 형식으로 출력한다.
3. bounds 를 0 부터 asize 까지 바꾸며 valid 비율을 표로 출력한다(Homework 5번). 예상: 비율 ≈ bounds / asize.

더 나아가기: ex3 를 고쳐 `paging-multilevel-translate.py` 의 메모리 덤프(`page N: ...` 줄)를 표준 입력으로 받아 같은 답을 내는지 `-c` 출력과 비교한다(PDE/PTE 1바이트, 0x80 = valid).
