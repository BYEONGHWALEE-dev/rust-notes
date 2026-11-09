# Homework 풀이 — OSTEP 16장 segmentation.py
> 검증: 시뮬레이터는 실행하지 않았다(손 계산). 시드별 답은 **`-c` 옵션으로 확인할 것**. 시뮬레이터 규칙(아래 절반 segment 0 +방향, 위 절반 segment 1 −방향, `PA1 = base1 − (asize − VA)`)은 README 기준 기억이므로 첫 실행 때 `-c` 로 함께 확인한다.

## 설정 `-a 128 -p 512 -b 0 -l 20 -B 512 -L 20`
- VA 7비트(128). VA < 64 면 segment 0, VA ≥ 64 면 segment 1.
- segment 0: VA 0~19 valid, PA = VA (base 0). 물리 [0, 20).
- segment 1: VA ≥ 128 − 20 = 108 이면 valid, PA = 512 − (128 − VA). 물리 [492, 512).

1. **시드 0, 1, 2** — 위 규칙으로 각 VA 를 번역한다. 예: VA 108 → 492, VA 127 → 511, VA 17 → 17, VA 20~107 → violation. 시드별 VA 목록과 답은 **`-c` 옵션으로 확인할 것**.
2. segment 0 최고 legal = **19**, segment 1 최저 legal = **108**. illegal 은 **20 ~ 107**, 그중 최저 20, 최고 107. 확인: `-A 19,20,107,108 -c` → valid, violation, violation, valid 가 나와야 한다.
3. VA 0, 1 과 14, 15 만 valid → `--l0 2`, `--l1 2`. base 는 물리 메모리 안이고 겹치지만 않으면 된다. 예: `--b0 0 --l0 2 --b1 16 --l1 2` (segment 1 물리 [14, 16)) 또는 `--b1 128 --l1 2` (물리 [126, 128)). (`-c` 로 확인할 것)
4. 무작위 VA 가 [0, asize) 에서 고르게 나오면 valid 비율 ≈ **(limit0 + limit1) / asize**. 90% 로 만들려면 `-l` 과 `-L` 의 합을 asize 의 0.9 정도로 둔다(각각 asize/2 를 넘을 수는 없다). 예: `-a 1k` 에서 `-l 460 -L 460`. base 는 비율과 무관하고, 물리 메모리 안에 들어가기만 하면 된다.
5. **가능하다.** `-l 0 -L 0` 이면 어떤 VA 도 valid 하지 않다.

## 손 계산 연습 (problems/q02 와 같은 규칙)
`-a 1k -p 16k -b 1000 -l 300 -B 4000 -L 200` 의 답은 [q02.md](q02.md) 표를 본다.
