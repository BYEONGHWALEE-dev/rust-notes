<!-- 문제 q02 — 유형: 계산 | 난이도: ★★☆ | OSTEP 16 Homework (segmentation.py 와 같은 규칙) -->
# q02 — segmentation.py 식 2-세그먼트 변환 (손 계산)

segmentation.py 의 모델(README 기준, 레포에서 확인): 주소 공간을 반으로 나눠 **아래 절반은 segment 0(+방향)**, **위 절반은 segment 1(−방향)**.
- segment 0: VA < limit0 이면 valid, PA = base0 + VA
- segment 1: VA ≥ asize − limit1 이면 valid, PA = base1 − (asize − VA)

설정: `-a 1k -p 16k -b 1000 -l 300 -B 4000 -L 200` (asize 1024, psize 16384).

1. VA 는 몇 비트이고, 세그먼트를 고르는 비트는 어느 것인가?
2. VA 0, 299, 300, 511, 512, 823, 824, 900, 1023 을 번역하라(violation 이면 그렇게 적는다).
3. segment 0 의 가장 높은 legal VA, segment 1 의 가장 낮은 legal VA, illegal 구간 전체는?
4. 무작위 VA 중 valid 비율은 약 얼마인가?
5. 이 설정이 물리 메모리 안에서 겹치지 않는지 확인하라(두 세그먼트의 물리 구간).
