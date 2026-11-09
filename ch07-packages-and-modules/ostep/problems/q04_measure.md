<!-- 문제 q04 — 유형: 계산 | 난이도: ★★☆ | OSTEP 6장 ASIDE "How long context switches take", Homework (Measurement) -->
# q04 — 측정값으로 system call·context switch 비용 계산

1. `gettimeofday()`의 해상도가 1µs다. 측정 구간의 시작과 끝을 각각 이 타이머로 잰다(양 끝에서 최대 1µs씩 오차). system call 1회가 약 0.1µs라고 할 때, 타이머 오차가 전체 측정 시간의 **1% 이하**가 되려면 system call을 최소 몇 번 반복해야 하나?
2. 0바이트 `read()`를 1,000,000번 부르는 데 0.23초 걸렸다. 1회 비용은?
3. 파이프 핑퐁(lmbench 방식)으로 왕복 100,000회에 0.45초 걸렸다. 왕복 1회에는 context switch 2회와 system call 4회(write 2, read 2)가 들어 있다. system call 1회를 2번의 값으로 두고 context switch 1회 비용을 추정하라.
4. OSTEP ASIDE: 1996년 200MHz CPU에서 system call 약 4µs, context switch 약 6µs. 이를 **CPU 사이클 수**로 바꿔라. 4GHz CPU에서 system call이 0.23µs라면 몇 사이클인가? 사이클로 보면 얼마나 좋아졌나? 왜 클록만큼 좋아지지 않았을까?
5. timer interrupt 주기(time slice)가 10ms이고 context switch 1회가 2µs라면 CPU 시간 중 전환에 쓰는 비율은? time slice를 10µs로 줄이면? (비율 = 전환 시간 / (time slice + 전환 시간))
