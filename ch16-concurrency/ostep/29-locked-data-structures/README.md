# OSTEP 29장 — Lock-based Concurrent Data Structures

- PDF(v0.91 기준) 333~345쪽. 공식 무료 PDF: https://pages.cs.wisc.edu/~remzi/OSTEP/threads-locks-usage.pdf (목차: https://pages.cs.wisc.edu/~remzi/OSTEP/)
- Rust 짝: 16.3 `Mutex<T>`, `Arc<T>`, 8장 컬렉션(Vec, HashMap)

## 왜 이 Rust 절과 묶나

- 28장에서 락을 만들었으니 29장은 락을 **어디에, 몇 개** 둘지다. 카운터·리스트·큐·해시 테이블에 락을 붙이며 correctness와 performance(확장성)를 함께 본다.
- Rust에서는 "락이 데이터를 소유"하므로 락의 개수와 위치가 곧 **타입 구조**다: `Mutex<HashMap>`(락 하나) vs `Vec<Mutex<Vec<..>>>`(bucket마다 락). 설계 결정이 타입에 그대로 드러난다.

## 읽기 포인트

| 절 | 꼭 잡을 개념 |
|---|---|
| 29 도입 | 자료구조에 락을 더해 thread safe하게. 핵심 질문: 정확하면서 **동시성(성능)** 을 어떻게 얻나. |
| 29.1 Concurrent Counters | 락 하나짜리 카운터는 정확하지만 스레드가 늘면 느려진다(perfect scaling 실패). **approximate counter**: CPU별 지역 카운터 + 전역 카운터, threshold S마다 옮긴다. S가 크면 빠르고 부정확. |
| 29.2 Concurrent Linked Lists | 큰 락 하나로 insert/lookup 보호. malloc처럼 실패할 수 있는 일은 락 밖으로 빼고, 반환 경로를 하나로 모아 unlock 누락을 막는다. **hand-over-hand locking**(노드마다 락)은 이론상 동시성이 높지만 락 비용 때문에 실제로는 빠르지 않은 경우가 많다. |
| 29.3 Concurrent Queues | Michael & Scott 큐: head 락과 tail 락을 따로 두고 dummy 노드로 enqueue/dequeue를 분리. (raw pointer가 필요해 Rust 구현은 19장 이후 과제로) |
| 29.4 Concurrent Hash Table | bucket마다 리스트 하나·락 하나 → 서로 다른 bucket은 병렬. 확장성이 매우 좋다. |
| 29.5 Summary | **조기 최적화 금지**: 큰 락 하나로 시작하고, 성능 문제가 확인되면 쪼갠다(Linux BKL의 역사). 락이 많아질수록 순서 규칙(32장)이 중요해진다. |

## 세션 진행안 (1세션, 60분)

1. **범위**: 29.1~29.5.
2. **설명**: `examples/approx-counter`로 정확/근사 카운터 비교(값과 시간) → `examples/bucket-hash`로 fine-grained locking.
3. **문제**: q01(계산) → q04(구현) → q02(고쳐 보세요) → q03(출력 예측).
4. **피드백**: answers/로 채점.
5. **3줄 요약**.

## 예제

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [approx-counter](examples/approx-counter/src/main.rs) | 전역 락 카운터 vs approximate counter(S=1024): 값과 시간 | `cd examples/approx-counter && cargo run --release` | 미실행(rustc 없음). `precise: value=4000000` / `approx : get() before flush=3997696` / `approx : flush()=4000000` (확정). `time(ms): …`는 실행마다 다름(approx가 더 빠를 것으로 예상) |
| [bucket-hash](examples/bucket-hash/src/main.rs) | bucket마다 Mutex를 둔 해시 테이블, 검색+삽입을 한 락 안에서 | `cd examples/bucket-hash && cargo run --release` | 미실행. `len = 4000` / `get(30) = Some(900)` / `get(3999) = Some(15992001)` / `get(4000) = None` / `insert(30, 0) = Some(900)` / `len = 4000` |

## 문제

| 문제 | 유형 | 난이도 | 주제 |
|---|---|---|---|
| [q01](problems/q01_approx_trace.md) | 계산 | ★★☆ | approximate counter 추적, 오차 상한 |
| [q02](problems/q02_reentrant_lock.rs) | 고쳐 보세요 | ★★☆ | 같은 락 재진입 deadlock, 나눠 잡으면 생기는 check-then-act |
| [q03](problems/q03_hash_output.rs) | 출력 예측 | ★★☆ | bucket 락 해시 테이블, 무엇이 확정이고 무엇이 아닌가 |
| [q04](problems/q04_approx_impl.rs) | 구현 | ★★☆ | approximate counter update/flush, 락 순서 |

Homework: [homework/README.md](homework/README.md) (측정 코드 과제)

## 3줄 요약

1. 
2. 
3. 
