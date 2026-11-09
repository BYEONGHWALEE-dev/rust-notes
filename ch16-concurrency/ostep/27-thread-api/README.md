# OSTEP 27장 — Interlude: Thread API

- PDF(v0.91 기준) 299~309쪽. 공식 무료 PDF: https://pages.cs.wisc.edu/~remzi/OSTEP/threads-api.pdf (목차: https://pages.cs.wisc.edu/~remzi/OSTEP/)
- Rust 짝: 16.1 스레드(spawn, join, move), 16.3 Mutex, (책 밖) `std::sync::Condvar`

## 왜 이 Rust 절과 묶나

- 27장은 POSIX pthread API를 훑는 "인터루드"다. Rust std의 스레드 API가 거의 1:1로 대응하므로 **대응표를 만들며** 차이를 보면 된다.
- 차이의 핵심: C API는 `void *`로 무엇이든 넘기고 받으며 규칙(락 쥐고 wait, 스택 포인터 반환 금지)은 문서에만 있다. Rust API는 그 규칙을 **타입**(`JoinHandle<T>`, `MutexGuard`, `Condvar::wait(guard)`)으로 강제한다.

## 대응표

| pthread (C) | Rust std | 차이 |
|---|---|---|
| `pthread_create(&t, attr, f, arg)` | `thread::spawn(move \|\| ...)` / `thread::Builder` | 인자는 `void *` 하나 ↔ 클로저가 필요한 값을 move로 캡처 |
| `pthread_join(t, &ret)` | `handle.join()` | `void **` ↔ `Result<T>`(panic이면 Err) |
| `pthread_mutex_t`, `lock`/`unlock` | `Mutex<T>`, `lock()` → `MutexGuard` | 락과 데이터가 분리 ↔ 락이 데이터를 **소유**, unlock은 guard drop |
| `PTHREAD_MUTEX_INITIALIZER` / `pthread_mutex_init` | `Mutex::new(v)` | 초기화 누락 불가 |
| `pthread_mutex_trylock`, `timedlock` | `try_lock()` | timedlock에 해당하는 std API 없음 |
| `pthread_cond_wait(&c, &m)` | `cvar.wait(guard)` / `wait_while` | 락 쥔 증거(guard)를 넘겨야만 호출 가능 |
| `pthread_cond_signal` / `broadcast` | `notify_one` / `notify_all` | 같음 |
| 반환값 검사(rc != 0) | `unwrap()` / `?` | 락 poisoning: 락을 쥔 스레드가 panic하면 이후 `lock()`이 Err |
| `cc ... -pthread` | 별도 플래그 없음 | |

## 읽기 포인트

| 절 | 꼭 잡을 개념 |
|---|---|
| 27.1 Thread Creation | 인자는 `void *` 하나 → 여러 값을 넘기려면 struct로 묶어 포인터를 넘긴다. |
| 27.2 Thread Completion | `pthread_join`으로 기다리고 반환값을 받는다. **스레드 스택에 할당한 것의 포인터를 반환하지 말 것.** 단순히 create 후 바로 join하면 그냥 함수 호출과 같다. |
| 27.3 Locks | `pthread_mutex_lock/unlock`으로 critical section을 감싼다. 초기화를 잊지 말 것, 반환 코드를 검사할 것(wrapper 함수 권장). |
| 27.4 Condition Variables | 기다리기는 CV + 락. 규칙: wait/signal 전후로 락을 쥐고, 조건은 `while`로 재확인. 플래그를 spin하며 기다리는 ad-hoc 동기화는 비효율적이고 버그가 잘 난다. |
| 27.5 Compiling and Running | `#include <pthread.h>`, 링크할 때 `-pthread`. |

## 세션 진행안 (1세션, 45~60분)

1. **범위**: 27.1~27.5 + Rust 16.1 복습.
2. **설명**: 위 대응표를 직접 채워 보고 비교 → `examples/c/thread_api.c`와 `examples/thread-api`를 나란히 읽는다.
3. **문제**: q01(C 대응) → q02(출력 예측) → q03(컴파일될까?).
4. **피드백**: answers/로 채점.
5. **3줄 요약**.

## 예제

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [c/thread_api.c](examples/c/thread_api.c) | struct 인자, heap 반환값 join, mutex, cond + while | `cc -Wall -o /tmp/thread_api examples/c/thread_api.c -lpthread && /tmp/thread_api` | 실행함(clang, macOS): `thread 0: sum=55` / `thread 1: sum=5050` / `thread 2: sum=500500` / `total=505605` (join 순서로 출력하므로 확정) |
| [thread-api](examples/thread-api/src/main.rs) | 같은 프로그램을 spawn/JoinHandle<T>/Mutex/Condvar로 | `cd examples/thread-api && cargo run` | 미실행(rustc 없음). C와 같은 4줄 |

## 문제

| 문제 | 유형 | 난이도 | 주제 |
|---|---|---|---|
| [q01](problems/q01_return_stack_pointer.c) | C 대응 | ★★☆ | 스레드 스택 주소 반환 → Rust `JoinHandle<T>` |
| [q02](problems/q02_join_values.rs) | 출력 예측 | ★☆☆ | join 순서와 출력 순서 |
| [q03](problems/q03_condvar_needs_guard.rs) | 컴파일될까? | ★★☆ | `Condvar::wait`가 guard를 받는 이유 |

Homework: [homework/README.md](homework/README.md) (helgrind 과제, macOS에서는 TSan으로 대체)

## 3줄 요약

1. 
2. 
3. 
