# 문제 q01 — 유형: 계산(추적) | 난이도: ★★☆ | OSTEP 31.1~31.3 (그림 31.6~31.8)

semaphore `s`. `sem_wait(s)`: 값을 1 줄이고, 결과가 음수면 잠든다. `sem_post(s)`: 값을 1 늘리고, 잠든 스레드가 있으면 하나 깨운다. (Dijkstra/OSTEP 본문 정의: 음수 값의 크기 = 기다리는 스레드 수)

## A. 락으로 쓰기

1. 초기값 X는 얼마여야 하나?
2. 스레드 T0, T1이 다음 순서로 실행될 때 값과 상태를 채워라.

| 단계 | 사건 | s 값 | T0 | T1 |
|---|---|---|---|---|
| 0 | 시작 | X | Ready | Ready |
| 1 | T0 sem_wait | | | |
| 2 | T0 critical section 중 interrupt → T1 sem_wait | | | |
| 3 | T0 critical section 끝, sem_post | | | |
| 4 | T1 깨어나 critical section, sem_post | | | |

## B. 순서 맞추기(부모가 자식을 기다림)

부모: `sem_init(&s, 0, X); create(child); sem_wait(&s); printf("parent: end");`
자식: `printf("child"); sem_post(&s);`

3. X는 얼마여야 하나?
4. (a) 부모가 먼저 sem_wait까지 가는 경우, (b) 자식이 먼저 끝까지 실행되는 경우 각각 s의 값 변화를 적어라. 두 경우 모두 올바르게 동작하나?

## C. 초기값 고르기

5. 다음 각각의 초기값은? (a) 동시에 최대 3개 스레드까지만 들어갈 수 있는 구역, (b) bounded buffer(MAX칸)의 `empty`와 `full`, (c) reader-writer lock의 `writelock`.
6. 규칙으로 정리: "초기값 = 초기화 직후 **즉시 나눠 줄 수 있는 자원의 수**"가 맞는지 A~C로 확인하라.
