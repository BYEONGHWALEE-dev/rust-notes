<!-- 문제 q06 — 유형: 계산 | 난이도: ★★☆ | OSTEP 7.8 Incorporating I/O (그림 7.8·7.9) -->
# q06. I/O와 CPU 겹치기(overlap)

A와 B는 시각 0에 도착하고 둘 다 CPU를 총 50 ms 쓴다.
- A: CPU 10 ms → I/O 10 ms 를 5번 반복한다(마지막 CPU 구간 뒤에도 I/O 10 ms).
- B: CPU 50 ms, I/O 없음.
- I/O 중인 작업은 blocked 상태라 CPU를 쓰지 않는다.

1. 겹치기 없음: A를 끝까지(마지막 I/O 완료 포함) 돌린 뒤 B를 돌린다. B의 완료 시각과 0~B 완료까지의 CPU 이용률(utilization)은?
2. 겹치기 있음: A의 CPU 10 ms 구간 하나하나를 독립 작업으로 보고 STCF로 스케줄한다. CPU 타임라인을 10 ms 단위로 적고, A와 B의 완료 시각과 CPU 이용률을 구하라.
3. 2에서 "A를 독립 작업 5개로 본다"는 아이디어가 interactive 작업에 왜 유리한지 한 줄로 적어라.
