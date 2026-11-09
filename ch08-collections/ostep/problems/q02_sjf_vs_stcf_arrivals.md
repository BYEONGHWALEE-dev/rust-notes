<!-- 문제 q02 — 유형: 계산 | 난이도: ★★☆ | OSTEP 7.4 SJF, 7.5 Shortest Time-to-Completion First (STCF) -->
# q02. 늦게 도착한 짧은 작업: SJF vs STCF

A(길이 100)는 시각 0에, B(길이 10)와 C(길이 10)는 시각 10에 도착한다.
response = 첫 실행 시각 - 도착 시각, turnaround = 완료 시각 - 도착 시각이다.

1. 비선점(non-preemptive) SJF의 타임라인, 평균 turnaround, 평균 response를 구하라.
2. 선점(preemptive) STCF의 타임라인, 평균 turnaround, 평균 response를 구하라.
3. 같은 워크로드를 RR(time slice 10)로 돌리면 결과가 STCF와 같다. 시각 10에 준비 큐가 어떤 순서인지 근거로 설명하라.
   (규칙: 시각 t에 도착한 작업은 방금 time slice를 다 쓴 작업보다 먼저 큐 뒤에 붙는다.)

예제 `examples/sched-stcf-arrivals`의 출력과 맞춰 본다.
