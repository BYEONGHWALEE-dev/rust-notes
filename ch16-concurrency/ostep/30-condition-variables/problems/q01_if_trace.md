# 문제 q01 — 유형: 계산(추적) | 난이도: ★★☆ | OSTEP 30.2 Broken Solution (그림 30.6~30.7)

칸 1개 버퍼, `count`(0 또는 1), 락 `m`, CV 하나 `cond`. **if로 한 번만 검사**한다.

```c
void *producer(void *arg) {               void *consumer(void *arg) {
  for (...) {                               for (...) {
p1  lock(&m);                             c1  lock(&m);
p2  if (count == 1)                       c2  if (count == 0)
p3    wait(&cond, &m);                    c3    wait(&cond, &m);
p4  put(i);                               c4  int tmp = get();   // assert(count == 1)
p5  signal(&cond);                        c5  signal(&cond);
p6  unlock(&m);                           c6  unlock(&m);
  }                                         }
}                                         }
```

consumer 2개(Tc1, Tc2), producer 1개(Tp). 다음 순서로 실행된다.

1. Tc1: c1, c2, c3 (버퍼가 비어 잠든다)
2. Tp: p1, p2, p4, p5, p6 (넣고 signal → Tc1이 "ready"가 됨, 아직 실행은 안 됨)
3. Tp: p1, p2, p3 (버퍼가 차 있어 잠든다)
4. **Tc2**: c1, c2, c4, c5, c6 (Tc1보다 먼저 스케줄됨)
5. Tc1: (c3에서 깨어나 락을 다시 잡고) c4

## 질문

1. 각 단계 뒤 `count`, 각 스레드 상태(Running/Ready/Sleep)를 표로 적어라.
2. 5단계에서 무슨 일이 일어나나? `examples/c/pc_if_vs_while.c`의 실제 출력과 연결하라.
3. 이 문제를 **Mesa semantics**와 **Hoare semantics**라는 말로 설명하라. 어느 쪽이었다면 if로도 괜찮았나?
4. `if`를 `while`로만 바꾸면 이 시나리오는 해결된다. 그래도 CV가 하나면 남는 문제는? (→ q04)
