# 문제 q03 — 유형: 계산 | 난이도: ★★☆ | OSTEP 28.8 Evaluating Spin Locks / 28.11 Fetch-And-Add

## A. ticket lock 추적

`ticket = 0`, `turn = 0`에서 시작. `lock()`은 `myturn = FetchAndAdd(&ticket)` 후 `turn == myturn`이 될 때까지 spin, `unlock()`은 `turn = turn + 1`.

| 단계 | 사건 | ticket | turn | A myturn | B myturn | C myturn | 락 보유자 |
|---|---|---|---|---|---|---|---|
| 0 | 시작 | 0 | 0 | - | - | - | 없음 |
| 1 | A lock() | | | | | | |
| 2 | B lock() | | | | | | |
| 3 | C lock() | | | | | | |
| 4 | A unlock() | | | | | | |
| 5 | A lock() (다시) | | | | | | |
| 6 | B unlock() | | | | | | |
| 7 | C unlock() | | | | | | |

1. 표를 채워라.
2. 5단계에서 A는 B·C보다 먼저 다시 락을 얻을 수 있나? test-and-set spin lock이었다면?

## B. spin 낭비 계산

CPU 1개, round-robin, time slice 10ms. 스레드 N개가 같은 spin lock을 쓴다. 스레드 T0가 락을 잡은 직후 timer interrupt로 선점되었고, 나머지 N−1개 스레드는 모두 이 락을 기다리며 spin한다(각자 자기 time slice를 다 쓸 때까지 돈다).

3. N = 5일 때 T0가 다시 실행되기까지 spin으로 버려지는 CPU 시간은?
4. N = 100이면? 이 낭비를 줄이는 OSTEP의 두 방법(28.13, 28.14)을 적고, 각각 남는 문제를 한 줄씩 적어라.
5. CPU가 여러 개이고 critical section이 아주 짧다면 spin lock이 오히려 나은 이유는?
