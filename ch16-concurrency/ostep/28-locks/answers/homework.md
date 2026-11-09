# 28장 Homework 풀이 (손 계산·추론)

> 검증: 시뮬레이터 미실행. `.s` 파일 내용은 레포에서 확인하고 **-c 옵션으로 확인할 것.** 아래는 각 파일이 질문 요지대로의 구조(flag.s: 일반 load/store로 flag 검사 후 설정, 공유 카운터 증가, flag 해제, bx번 반복)라고 가정한 추론이다.

1. `flag.s`: `flag`가 0이 될 때까지 돌고(acquire), 1로 설정한 뒤 공유 count를 증가, flag를 0으로(release). 그림 28.1의 어셈블리 버전.
2. 기본 interrupt 간격이 한 스레드 전체 실행보다 길면 스레드가 차례로 실행되어 **우연히** 정답이 나온다. flag는 마지막 release 뒤 **0**.
3. bx=2면 각 스레드가 critical section을 2번 돈다. 간격이 충분히 크면 여전히 정답(count = 4), flag는 0.
4. flag의 "load → test → store 1" 사이에서 전환되면 두 스레드가 모두 flag=0을 보고 진입 → count가 모자란다. **작은 `-i`(1, 2, 3 …)일수록 나쁜 결과가 잘 나오고**, 간격이 한 반복 길이와 맞아떨어져 검사·설정 사이에 전환이 걸리지 않는 값에서는 우연히 정답. "좋은 결과"는 락이 옳아서가 아니라 운이다.
5. acquire: `mov $1, %ax` → `xchg %ax, mutex` → `test $0, %ax` → 0이 아니면 다시. release: `mov $0, mutex`. (실제 명령은 파일에서 확인)
6. **항상 정확**하다(xchg가 원자적). 하지만 락을 쥔 스레드가 선점되면 다른 스레드는 자기 차례 내내 xchg 루프를 돈다 → 낭비. 정량화: `-c` 출력에서 "락을 못 얻고 돈 명령 수 / 전체 명령 수" 비율을 세면 된다.
7. 예: 스레드 0이 xchg 직후 전환 → 스레드 1은 계속 1을 받아 돌아야 정상. 추가로 시험할 것: release 직후 전환, 두 스레드가 xchg를 연달아 하는 경우, 반복 끝 경계.
8. Peterson: `flag[self] = 1; turn = other; while (flag[other] && turn == other) spin;` → critical section → `flag[self] = 0`.
9. interrupt 간격에 따라 한 스레드가 잠깐 spin하거나 바로 진입하는 등 trace가 달라지지만 **최종 count는 항상 정답**이어야 한다(x86.py는 순차 일관성 메모리 모델로 시뮬레이션하므로).
10. 보여야 할 경우: (a) 두 스레드가 거의 동시에 flag를 세우는 경우 — 나중에 `turn`을 쓴 쪽이 양보하므로 한 쪽만 진입(mutual exclusion), (b) 한 스레드만 원할 때 즉시 진입(progress), (c) 둘 다 원할 때 영원히 둘 다 기다리지 않음(deadlock 없음), (d) 한 스레드가 연속으로 독점하지 못함(bounded waiting). `-P`로 각 경우의 스케줄을 만들어 확인.
