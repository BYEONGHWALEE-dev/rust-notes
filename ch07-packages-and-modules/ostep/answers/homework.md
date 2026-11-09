# OSTEP 6장 Homework 풀이 (측정)

> 검증: 실행함(clang, macOS). 환경: Apple M4 Pro(14코어), macOS(Darwin 24.6.0), Apple clang 16.0.0, `-O2`. 각 프로그램 3회 실행. **결과는 환경 의존이다.** 다른 기계·OS·부하에서는 몇 배 다를 수 있다. Linux(`bh_dev`) 측정은 하지 않았다.

## 측정 결과

| 항목 | 1회차 | 2회차 | 3회차 |
|---|---|---|---|
| `gettimeofday` 최소 증가폭 | 1 µs | 1 µs | 1 µs |
| `clock_gettime(CLOCK_MONOTONIC)` 1회 | 23.1 ns | 13.2 ns | 13.2 ns |
| `read(fd, buf, 0)` 1회 (`/dev/null`) | 234.1 ns | 224.7 ns | 222.9 ns |
| `getppid()` 1회 | 86.0 ns | 83.0 ns | 84.7 ns |
| user mode 덧셈 1회 (비교) | 0.24 ns | 0.22 ns | 0.22 ns |
| 파이프 핑퐁 왕복 1회 | 4374 ns | 4736 ns | 4556 ns |
| 왕복 / 2 | 2187 ns | 2368 ns | 2278 ns |

## Q1·Q2. system call 비용과 타이머

- `gettimeofday`는 µs 단위로만 바뀐다(최소 증가폭 1µs). system call 1회(약 0.1~0.2µs)보다 해상도가 거칠어서 한 번씩은 잴 수 없다. 100만 번 반복해 전체 약 0.2초를 재면 해상도 오차는 무시할 만하다(q04 1번).
- 그래서 실제 측정은 ns 단위 `clock_gettime(CLOCK_MONOTONIC)`로 했다. 이 호출은 약 13ns로 system call보다 훨씬 싸다. macOS·Linux 모두 이런 시간 함수는 커널에 들어가지 않고 user 공간에서 읽는 경로(commpage, vDSO)가 있기 때문으로 보인다.
- 0바이트 `read`: **약 225ns**, `getppid`: **약 85ns**. 같은 "system call"이어도 커널 안에서 하는 일(파일 디스크립터 조회, 파일 객체 잠금 등)에 따라 2~3배 차이 난다. mode 전환 자체의 하한은 `getppid` 쪽에 가깝다.
- 비교: user mode 덧셈 1회는 0.22ns. system call은 그보다 **수백 배** 비싸다. LDE가 "평소에는 직접 실행, 필요할 때만 trap"인 이유다.
- OSTEP ASIDE의 1996년 값(4µs)과 비교하면 시간으로는 약 20~50배 빨라졌다.

## Q3. context switch 비용

- 왕복 약 **4.5µs**, 왕복/2 약 **2.3µs**. 여기서 system call 4회(약 4 × 0.2µs = 0.8~0.9µs)를 빼면 switch 1회는 대략 **1.8µs** 안팎으로 추정된다(q04 3번과 같은 계산).
- **주의 (macOS의 한계)**: macOS에는 프로세스를 특정 코어에 고정하는 공개 API가 없다(`thread_policy_set`의 affinity tag는 힌트일 뿐이고 Apple Silicon에서는 무시된다고 알려져 있다). 14코어 기계라서 두 프로세스가 **서로 다른 코어**에서 돌았을 가능성이 크다. 그러면 이 값은 "같은 코어에서 레지스터를 바꿔 끼우는 비용"이 아니라 "다른 코어에 있는 잠든 프로세스를 깨우는 지연(IPI, 코어 wake-up)"에 가깝다. 같은 코어라면 더 작을 수도, 캐시가 오염되어 더 클 수도 있다. 이 측정만으로는 판단할 수 없다.
- Linux에서 `taskset -c 0`으로 한 코어에 묶고 다시 재서 비교해 볼 것(미실행).

## Q4. CPU 고정

- Linux: `sched_setaffinity(0, sizeof(set), &set)`(코드 안에서) 또는 `taskset -c 0 ./prog`(밖에서). fork한 자식은 부모의 affinity를 물려받으므로 fork 전에 한 번만 설정하면 된다.
- macOS: 위 Q3 주의 참고. 코어 고정 실험은 Linux 서버에서 한다.

## Rust 확장 과제 (미실행)

```rust
use std::time::Instant;

fn main() {
    const N: u32 = 1_000_000;
    let t0 = Instant::now();
    let mut sink = 0u32;
    for _ in 0..N {
        sink = sink.wrapping_add(std::process::id());
    }
    let ns = t0.elapsed().as_nanos() as f64 / N as f64;
    println!("process::id() 1회: {ns:.1} ns (sink {sink})");
}
```
`std::process::id()`가 C `getpid()`를 그대로 부르는지, 결과가 `getppid()`(약 85ns)와 비슷한지 확인하라. 훨씬 작다면 libc나 OS가 값을 캐시하고 있다는 뜻이다. `sink`를 출력하는 이유는 최적화로 루프가 통째로 지워지는 것을 막기 위해서다.
