# OSTEP 16장 Homework 안내 — `segmentation.py`

원문 질문을 옮기지 않고 요지만 적는다. 정확한 문구는 16장 PDF 의 Homework 절을 본다.
풀이: [../answers/homework.md](../answers/homework.md)

## 준비

```sh
git clone https://github.com/remzi-arpacidusseau/ostep-homework
cd ostep-homework/vm-segmentation     # 폴더 이름은 레포에서 확인할 것
python3 segmentation.py -h
python3 segmentation.py -a 128 -p 512 -b 0 -l 20 -B 512 -L 20 -s 0       # 문제만
python3 segmentation.py -a 128 -p 512 -b 0 -l 20 -B 512 -L 20 -s 0 -c    # 답 포함
python3 segmentation.py -a 16 -p 128 -A 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15 --b0 0 --l0 2 --b1 16 --l1 2 -c
```

시뮬레이터 모델(README 기준, 레포에서 확인): 세그먼트 2개. 주소 공간 아래 절반은 segment 0(+방향, base0/limit0), 위 절반은 segment 1(−방향, base1/limit1). `-b`/`-l` 과 `--b0`/`--l0` 은 같은 뜻의 옵션이다.

- 시뮬레이터는 문제를 내고, `-c` 를 붙이면 답을 보여 준다. **먼저 손으로 풀고 `-c` 로 채점**한다.
- 레포의 질문 번호·문구는 이 PDF(v0.91)와 조금 다를 수 있다.

## 질문 요지

1. `-a 128 -p 512 -b 0 -l 20 -B 512 -L 20` 에 시드 0, 1, 2 를 주고 생성된 VA 를 번역하라.
2. 같은 설정에서 segment 0 의 가장 높은 legal VA, segment 1 의 가장 낮은 legal VA, 주소 공간 전체에서 가장 낮은/높은 illegal VA 는? `-A` 로 어떻게 확인하나?
3. 16바이트 주소 공간, 128바이트 물리 메모리. VA 0~15 를 차례로 넣었을 때 결과가 "valid, valid, violation, …, violation, valid, valid" 가 되도록 base/limit 를 정하라.
4. 무작위 VA 의 약 90% 가 valid 가 되게 하려면 어떤 파라미터가 중요한가?
5. valid 한 VA 가 하나도 없게 할 수 있나? 어떻게?

## 확장 과제 — Rust 로 시뮬레이터 일부 짜 보기

1. `problems/q05_two_segment_mmu.rs` 를 풀면 segmentation.py 의 번역 규칙이 완성된다.
2. 여기에 `ch19-advanced-features/ostep/examples/ex4-tlb-sim` 의 LCG 를 붙여 `[0, asize)` 의 무작위 VA `n` 개를 만들고 `VA  0: 0x0000006c (decr:  108) --> VALID in SEG1: 0x000001ec (decr:  492)` 비슷한 형식으로 출력한다(정확한 출력 형식은 `-c` 결과를 보고 맞춘다).
3. limit 을 바꿔 가며 valid 비율을 표로 찍어 Homework 4번의 답(비율 ≈ (limit0 + limit1) / asize)을 확인한다.
