# OSTEP 31장 — Semaphores

- PDF(v0.91 기준) 361~378쪽. 공식 무료 PDF: https://pages.cs.wisc.edu/~remzi/OSTEP/threads-sema.pdf (목차: https://pages.cs.wisc.edu/~remzi/OSTEP/)
- Rust 짝: 16.3 `Mutex<T>`, 16.2 채널, (책 밖) `Condvar`, `Barrier`, `RwLock`

## 왜 이 Rust 절과 묶나

- semaphore 하나로 락(초기값 1)과 순서 맞추기(초기값 0)를 모두 할 수 있다. 그런데 **Rust std에는 semaphore가 없다.** 직접 `Mutex<i64>` + `Condvar`로 만들어 보면(31.7) 락·CV·semaphore의 관계가 정리된다.
- 왜 없는지도 배울 거리다: semaphore는 데이터를 소유하지 않아 "무엇을 보호하는지"를 타입에 담을 수 없다. Rust는 용도별 도구(`Mutex<T>`, `RwLock<T>`, 채널, `Barrier`)를 준다.
- macOS 메모: OSTEP 코드의 `sem_init`(이름 없는 POSIX semaphore)은 macOS에서 **동작하지 않는다**(아래 C 예제로 확인).

## 읽기 포인트

| 절 | 꼭 잡을 개념 |
|---|---|
| 31.1 Definition | 정수 값을 가진 객체. `sem_wait`: 줄이고 음수면 잠든다. `sem_post`: 늘리고 하나 깨운다. 값이 음수면 그 크기 = 기다리는 스레드 수. **초기값이 동작을 정한다.** |
| 31.2 Binary Semaphores (Locks) | 초기값 1 → 락. |
| 31.3 Semaphores As CVs | 초기값 0 → "어떤 일이 일어날 때까지 기다리기". 값이 신호를 기억하므로 순서와 무관하게 동작. |
| 31.4 Producer/Consumer | `empty`(초기 MAX), `full`(초기 0). 생산자가 여럿이면 버퍼 조작에 상호 배제도 필요 → **락을 semaphore 기다림 바깥에서 잡으면 deadlock**(그림 31.11), 안쪽으로 좁혀야 한다(그림 31.12). |
| 31.5 Reader-Writer Locks | 첫 reader가 writelock을 잡고 마지막 reader가 놓는다. reader가 계속 오면 **writer starvation**. 복잡한 락은 오버헤드가 커서 단순한 락보다 느릴 수 있다(Hill의 법칙: 단순한 게 낫다). |
| 31.6 Dining Philosophers | 모두 왼쪽 포크부터 → 원형 대기 deadlock. 한 명만 순서를 뒤집으면 해결(Dijkstra). |
| 31.7 How To Implement | 락 + CV + 정수로 semaphore(Zemaphore)를 만든다. 반대(semaphore로 CV 만들기)는 어렵다. |

## 세션 진행안 (1~2세션)

**세션 A (60분)**
1. 범위: 31.1~31.4.
2. 설명: `examples/c/sem_init_macos.c`로 macOS의 한계 확인 → `examples/semaphore`의 Semaphore 구현과 데모 [1]~[3].
3. 문제: q01(추적) → q02(구현) → q03(락 순서 deadlock).
4. 피드백 / 5. 3줄 요약.

**세션 B (45분)**
1. 범위: 31.5~31.8.
2. 설명: 데모 [4] reader-writer → `examples/dining-philosophers`를 naive/기본으로 돌려 비교.
3. 문제: q04 + homework 일부.
4. 피드백 / 5. 3줄 요약.

## 예제

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [c/sem_init_macos.c](examples/c/sem_init_macos.c) | macOS에서 `sem_init`이 실패한다 | `cc -Wall -o /tmp/sem examples/c/sem_init_macos.c -lpthread && /tmp/sem` | 실행함(clang, macOS). 컴파일 시 `warning: 'sem_init' is deprecated`, `'sem_destroy' is deprecated`. 실행: `sem_init failed: rc=-1 errno=78 (Function not implemented)`, 종료 코드 1 |
| [semaphore](examples/semaphore/src/main.rs) | Mutex+Condvar로 만든 Semaphore, 이진 세마포어=락, 순서 맞추기, bounded buffer, reader-writer | `cd examples/semaphore && cargo run --release` | 미실행(rustc 없음). `[1] binary semaphore: value=40000 max_inside=1` / `[2] parent: begin` / `[2] child` / `[2] parent: end` / `[3] bounded buffer: sum=55` / `[4] rwlock: value=2000` |
| [dining-philosophers](examples/dining-philosophers/src/main.rs) | 포크 = semaphore. 기본: 철학자 4만 반대 순서 → 끝남. `-- naive`: 모두 왼쪽부터 → deadlock | `cd examples/dining-philosophers && cargo run --release` (`-- naive`) | 미실행. 기본: `philosopher 0 ate 100 times` … `philosopher 4 ate 100 times` / `total meals = 500`. naive: 첫 끼의 sleep 때문에 거의 매번 아무것도 출력하지 않고 멈춤 |

## 문제

| 문제 | 유형 | 난이도 | 주제 |
|---|---|---|---|
| [q01](problems/q01_sem_trace.md) | 계산(추적) | ★★☆ | semaphore 값 추적, 초기값 고르기 |
| [q02](problems/q02_sem_impl.rs) | 구현 | ★★☆ | Mutex + Condvar로 Semaphore |
| [q03](problems/q03_sem_deadlock.rs) | 고쳐 보세요 | ★★★ | 락을 쥔 채 semaphore 대기 → deadlock |
| [q04](problems/q04_philosophers_output.rs) | 출력 예측 | ★★☆ | 식사하는 철학자, 순서 뒤집기 |

Homework: [homework/README.md](homework/README.md)

## 3줄 요약

1. 
2. 
3. 
