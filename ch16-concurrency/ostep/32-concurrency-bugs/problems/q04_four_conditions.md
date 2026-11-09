# 문제 q04 — 유형: 계산(추론) | 난이도: ★★☆ | OSTEP 32.3 Conditions for Deadlock / Prevention / Avoidance / Detect and Recover

deadlock이 생기려면 네 조건이 **모두** 성립해야 한다: ① mutual exclusion, ② hold-and-wait, ③ no preemption, ④ circular wait.

## 질문

1. 다음 기법이 각각 어느 조건을 깨는지(또는 어느 방식—avoidance/detection인지) 적어라.

   | 기법 | 깨는 조건 / 방식 |
   |---|---|
   | (a) 모든 락에 전역 순서를 정하고 그 순서로만 잡는다 | |
   | (b) 필요한 락 전부를 전역 락 `prevention` 하나로 감싸 한 번에 잡는다 | |
   | (c) `trylock` 실패 시 쥔 락을 모두 놓고 처음부터 다시 | |
   | (d) CAS로 락 없이(lock-free) 자료구조를 갱신 | |
   | (e) 스케줄러가 어떤 스레드가 어떤 락을 쓸지 미리 알고, 같은 락을 쓰는 스레드를 같은 CPU에서 순서대로 돌린다 | |
   | (f) 주기적으로 자원 그래프에서 cycle을 찾고, 찾으면 재부팅/롤백 | |
   | (g) Rust `Mutex<T>`를 쓴다 | |

2. (c)에서 생길 수 있는 새 문제(OSTEP이 이름 붙인 것)와 완화법은?
3. 락의 **주소 순서**로 잡는 방법(OSTEP의 `do_something(mutex_t *m1, mutex_t *m2)` 예)이 `examples/c/lock_order_deadlock.c`의 `ordered` 모드다. 같은 아이디어를 Rust에서 `&Mutex<T>` 두 개에 적용하려면 무엇을 비교하면 되나?
4. (e) 스케줄링 회피 예: CPU 2개, 스레드 T1·T2는 락 L1·L2를 모두, T3는 L2만, T4는 아무 락도 안 쓴다. deadlock이 절대 없으려면 어떤 스레드를 같은 CPU에 묶어야 하나? 이 방법의 대가는?
