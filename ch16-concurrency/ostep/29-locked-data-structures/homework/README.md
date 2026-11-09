# OSTEP 29장 Homework (Code) — 직접 재 보기

> 이 레포가 참고한 PDF(v0.91)의 29장에는 Homework 절이 없다. 최신판(threads-locks-usage.pdf)에는 시뮬레이터 없이 **직접 코드를 짜서 측정하는** 과제가 있다. 아래는 그 요지를 기억에 근거해 정리한 것이므로 최신 PDF에서 확인할 것. ostep-homework 레포에 이 장 폴더가 없을 수 있다(레포에서 확인).

## 질문 요지

1. 시간 측정부터: `gettimeofday()`(Rust: `std::time::Instant`)의 실제 해상도는? 아주 짧은 연산을 재려면 몇 번 반복해야 하나?
2. 락 하나짜리 카운터를 만들고 스레드 1, 2, 4, …개로 고정 횟수 증가 시간을 재라. 머신의 CPU 수는?(macOS: `sysctl -n hw.ncpu`, 이 Mac은 14)
3. approximate counter를 만들고 스레드 수·threshold를 바꿔 가며 재라. 본문 그래프와 비슷한가?
4. hand-over-hand locking 연결 리스트를 만들어 락 하나짜리 리스트보다 빠른 경우가 있는지 재라.
5. 좋아하는 다른 자료구조(B-tree 등)를 골라 락 하나 버전과 더 세밀한 락 버전을 만들고 비교하라.
6. 더 나아가 lock-free 기법(CAS)을 써 보라.

## Rust로 할 때 메모

- 2·3번: `examples/approx-counter`의 `THREADS`를 1, 2, 4, 8, 14로 바꿔 표를 만든다. 반드시 `--release`로.
- 4번: Rust에서 노드마다 `Mutex`를 둔 리스트(`Option<Arc<Mutex<Node>>>`)는 hand-over-hand에서 "다음 노드 락을 잡은 뒤 이전 guard를 놓기"가 수명 문제로 까다롭다. 이 어려움 자체가 공부거리다. 막히면 `Mutex<LinkedList<T>>`(락 하나) 버전과 `Vec<Mutex<..>>` 해시 버전 비교로 대신한다.
- 6번: `AtomicUsize::compare_exchange`로 lock-free 카운터, 또는 Treiber stack(raw pointer 필요 → 19장 이후).
