# OSTEP 30장 — Condition Variables

- PDF(v0.91 기준) 346~360쪽. 공식 무료 PDF: https://pages.cs.wisc.edu/~remzi/OSTEP/threads-cv.pdf (목차: https://pages.cs.wisc.edu/~remzi/OSTEP/)
- Rust 짝: 16.2 메시지 패싱(`mpsc::sync_channel`이 곧 bounded buffer), 16.3 `Mutex<T>`, (책 밖) `std::sync::Condvar`

## 왜 이 Rust 절과 묶나

- 락은 "동시에 들어오지 마"만 해결한다. 30장은 "어떤 조건이 될 때까지 **기다려**"(join, producer/consumer)를 condition variable로 푼다.
- Rust 16.2의 채널은 이 장의 producer/consumer를 라이브러리로 감싼 것이다. 직접 `Mutex<VecDeque>` + `Condvar` 두 개로 만들어 보면 채널 안에서 무슨 일이 일어나는지 보인다.

## 읽기 포인트

| 절 | 꼭 잡을 개념 |
|---|---|
| 30 도입 | 부모가 자식을 기다리는 join을 공유 변수 spin으로 하면 CPU 낭비. CV = 조건이 만족되지 않을 때 스레드가 줄 서서 잠드는 명시적 대기열. |
| 30.1 Definition and Routines | `wait(cond, mutex)`: 락을 **원자적으로 놓고** 잠들며, 깨어나면 락을 다시 잡고 돌아온다. `signal(cond)`. 상태 변수(`done`) 없이 CV만 쓰면 signal을 놓친다. 락 없이 상태를 바꾸면 검사와 잠들기 사이에 race. 규칙: **signal할 때도 락을 쥐어라.** |
| 30.2 Producer/Consumer | bounded buffer. ① if + CV 하나 → Mesa semantics 때문에 빈 버퍼에서 get. ② while + CV 하나 → 모두 잠들 수 있다. ③ **while + CV 두 개(empty/fill)** = 정답. 칸을 MAX개로 늘려 동시성 향상. |
| 30.2 Mesa vs Hoare | Mesa: signal은 힌트, 깨어난 시점의 상태 보장 없음 → **항상 while**. Hoare: 즉시 넘겨줌(구현 어려움). 실제 시스템은 Mesa. spurious wakeup도 while로 해결. |
| 30.3 Covering Conditions | 누구를 깨울지 모르면 `broadcast`(Rust `notify_all`)로 모두 깨우고 각자 재검사. 정확하지만 비쌀 수 있다. |
| 30.4 Summary | 락 + CV + 상태 변수 + while = 기다리기의 정석. |

## 세션 진행안 (1세션, 60~90분)

1. **범위**: 30.1~30.4 + Rust 16.2 채널 복습.
2. **설명**: `examples/c/pc_if_vs_while.c`로 if 버전이 실제로 깨지는 것을 본다 → q01로 손 추적 → `examples/bounded-buffer`로 정답 구조.
3. **문제**: q01 → q04 → q02 → q03.
4. **피드백**: answers/로 채점.
5. **3줄 요약**.

## 예제

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [c/pc_if_vs_while.c](examples/c/pc_if_vs_while.c) | 칸 1개 버퍼, producer 1 + consumer 2. `if` + CV 하나(그림 30.6) vs `while` + CV 두 개(그림 30.10) | `cc -Wall -O0 -o /tmp/pc examples/c/pc_if_vs_while.c -lpthread && /tmp/pc 1000000 if` (`while2`도) | 실행함(clang, macOS). `if`: 5번 모두 `BUG: empty buffer에서 get (gets_done=4)`, `(gets_done=2)` ×4 (**실행마다 다름**). `while2`: `mode=while2 consumed=1000000 (expected 1000000)` |
| [bounded-buffer](examples/bounded-buffer/src/main.rs) | `BoundedBuffer<T>`: Mutex<VecDeque> + not_full/not_empty Condvar + while/wait_while. producer 2, consumer 3, None sentinel | `cd examples/bounded-buffer && cargo run --release` | 미실행(rustc 없음). `consumed count = 2000` / `consumed sum = 2001000` (join 뒤 합계라 확정) |

## 문제

| 문제 | 유형 | 난이도 | 주제 |
|---|---|---|---|
| [q01](problems/q01_if_trace.md) | 계산(추적) | ★★☆ | if 버전이 깨지는 순서, Mesa vs Hoare |
| [q02](problems/q02_if_condvar.rs) | 고쳐 보세요 | ★★☆ | Rust에서도 if + Condvar 하나는 깨진다, spurious wakeup |
| [q03](problems/q03_pc_output.rs) | 출력 예측 | ★☆☆ | producer 1 / consumer 1이면 순서 확정 |
| [q04](problems/q04_single_cv_sleep.md) | 계산(추적) | ★★★ | CV 하나 + while에서 모두 잠들기, covering condition |

Homework: [homework/README.md](homework/README.md)

## 3줄 요약

1. 
2. 
3. 
