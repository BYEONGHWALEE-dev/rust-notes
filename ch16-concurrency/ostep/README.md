# 16장 × OSTEP 26~32 — 동시성 (로드맵 3단계)

Rust 16장 "겁 없는 동시성"과 OSTEP Concurrency 편(26~32장)을 함께 공부한다. 로드맵 3단계의 **직접 만들기** 과제는 `AtomicBool` 기반 `SpinLock<T>` + Drop으로 해제되는 guard를 `Mutex<T>` 모양으로 구현하는 것이다([28-locks](28-locks/)). 이것이 xv6 Rust 포팅의 **마일스톤 2(spinlock)** 로 이어진다.

- OSTEP 공식 무료 PDF 목차: https://pages.cs.wisc.edu/~remzi/OSTEP/
- 이 레포의 쪽 번호는 OSTEP v0.91 PDF 기준이다.

## 장별 디렉토리

| 디렉토리 | OSTEP 장 | PDF 쪽 | 공식 PDF | 예제 | 문제 |
|---|---|---|---|---|---|
| [26-threads-intro](26-threads-intro/) | 26 Concurrency: An Introduction | 284~298 | [threads-intro.pdf](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-intro.pdf) | 2 (C 1, Rust 1) | 4 |
| [27-thread-api](27-thread-api/) | 27 Interlude: Thread API | 299~309 | [threads-api.pdf](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-api.pdf) | 2 (C 1, Rust 1) | 3 |
| [28-locks](28-locks/) | 28 Locks | 310~332 | [threads-locks.pdf](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-locks.pdf) | 3 (C 1, Rust 2) | 4 |
| [29-locked-data-structures](29-locked-data-structures/) | 29 Lock-based Concurrent Data Structures | 333~345 | [threads-locks-usage.pdf](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-locks-usage.pdf) | 2 (Rust 2) | 4 |
| [30-condition-variables](30-condition-variables/) | 30 Condition Variables | 346~360 | [threads-cv.pdf](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-cv.pdf) | 2 (C 1, Rust 1) | 4 |
| [31-semaphores](31-semaphores/) | 31 Semaphores | 361~378 | [threads-sema.pdf](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-sema.pdf) | 3 (C 1, Rust 2) | 4 |
| [32-concurrency-bugs](32-concurrency-bugs/) | 32 Common Concurrency Problems | 379~393 | [threads-bugs.pdf](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-bugs.pdf) | 3 (C 1, Rust 2) | 4 |

각 디렉토리 구조: `README.md`(읽기 포인트·세션안·표) / `examples/`(Rust는 폴더마다 cargo 패키지, C는 `c/`) / `problems/` / `answers/`(qNN.md, homework.md) / `homework/README.md`.

## OSTEP 26~32 ↔ Rust 16장 절 매핑

| Rust 16장 절 | OSTEP | 연결 |
|---|---|---|
| 16.1 스레드 (`spawn`, `join`, `move`) | 26, 27 | 스레드 생성·완료, 실행 순서는 스케줄러가 정함. `JoinHandle<T>` ↔ `pthread_join`, `move` 클로저 ↔ `void *arg` |
| 16.2 메시지 패싱 (`mpsc`) | 30, 31 | 채널 = producer/consumer bounded buffer를 감싼 것(`sync_channel(n)`). 공유 대신 전달하면 race 자체가 사라진다 |
| 16.3 공유 상태 (`Mutex<T>`, `Arc<T>`) | 26, 28, 29 | race condition·critical section(26) → 락 만들기(28) → 락 붙인 자료구조(29). `MutexGuard`의 Drop = unlock |
| 16.4 `Sync`와 `Send` | 28, 32 | 직접 만든 락에 `unsafe impl Sync`가 필요한 이유(28). Send/Sync가 막는 것은 data race뿐, deadlock·논리적 race는 못 막음(32) |
| (책 밖) `Condvar`, `atomic`, `Barrier` | 27, 28, 30, 31 | CV(27·30), 원자 명령 test-and-set/CAS/fetch-and-add(28), semaphore를 Mutex+Condvar로 구현(31) |
| (미리 보기) 19.1 unsafe, `UnsafeCell` | 28 | SpinLock<T> 직접 구현에 필요 |

## 세션 진행안 (5세션)

각 세션은 **범위 → 설명 → 문제 3~4개 → 피드백 → 3줄 요약** 순서. 세부는 각 디렉토리 README.

| 세션 | 범위 | 핵심 활동 | 문제 |
|---|---|---|---|
| 1 | OSTEP 26, 27 + Rust 16.1 | C race 카운터를 직접 돌려 틀린 값 보기, Rust에서 같은 코드가 안 되는 이유, pthread ↔ std 대응표 | 26: q01~q04 중 3개, 27: q01·q03 |
| 2 | OSTEP 28.1~28.10 + Rust 16.3, 16.4 | flag 락이 깨지는 C 예제 → **SpinLock<T> 직접 만들기**(로드맵 3단계, xv6 마일스톤 2) | 28: q04 → q02 → q01 |
| 3 | OSTEP 28.11~28.17, 29 | ticket lock·yield·park, approximate counter, bucket 락 해시 | 28: q03, 29: q01·q02·q04 |
| 4 | OSTEP 30, 31 + Rust 16.2 | if vs while(C 예제로 실제 깨짐 확인), bounded buffer, Semaphore 직접 구현, 철학자 | 30: q01·q04, 31: q02·q03 |
| 5 | OSTEP 32 + 16장 전체 정리 | "Rust가 막는 것 / 못 막는 것" 분류, deadlock 재현과 lock ordering | 32: q01~q04 |

시간이 부족하면 3세션으로 줄인다: (1+2) 26~28.10 / (3+4) 28.11~31 / (5) 32.

## 환경 메모

- C 예제는 전부 이 Mac(Apple clang 16, 14코어)에서 `cc -Wall ... -lpthread`로 컴파일·실행해 출력을 각 README와 answers에 적었다. race·deadlock 예제의 결과는 **실행마다 다르다.**
- Rust 예제·문제는 이 Mac에 Rust가 없어 **실행하지 않았다**(Rust 1.67 문법 기준으로 작성). README의 Rust 예상 출력은 join·채널로 순서가 확정되는 값만 적었다.
- macOS에서는 `sem_init`이 동작하지 않고(31장), helgrind를 쓸 수 없다(27장). ThreadSanitizer(`-fsanitize=thread`)는 data race를 잡았지만 lock-order inversion은 보고하지 않았다(확인함).

## 3줄 요약

1. 
2. 
3. 
