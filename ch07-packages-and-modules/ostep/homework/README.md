# OSTEP 6장 Homework (Measurement) — system call과 context switch 비용 재기

시뮬레이터가 아니라 **실제 기계에서 C 코드로 재는 과제**다. ostep-homework 레포에 이 장 폴더가 있는지는 레포에서 확인(측정 과제라 시뮬레이터는 없다).

## 질문 요지

1. **system call 비용**: 간단한 system call(예: 0바이트 `read`)을 여러 번 반복하고 전체 시간을 반복 횟수로 나눠라.
2. **타이머 정밀도**: `gettimeofday()`는 µs 단위 값을 주지만 그만큼 정밀하다는 보장은 없다. 연속 호출로 실제 정밀도를 재고, 그것으로 반복 횟수를 정하라. 부족하면 x86의 `rdtsc` 같은 사이클 카운터를 써 보라.
3. **context switch 비용**: lmbench처럼 프로세스 두 개를 파이프 두 개로 잇고 1바이트씩 주고받게 하라. 한쪽이 read로 블록되면 OS가 다른 쪽으로 전환한다. 왕복 시간을 반복해 재라. (파이프 대신 UNIX socket 등도 가능)
4. **CPU 고정**: CPU가 여러 개면 두 프로세스를 같은 CPU에 묶어야 순수한 switch 비용이 된다. Linux는 `sched_setaffinity()`.

## 실행법

이 레포의 측정 코드: `../examples/c/syscall_cost.c`, `../examples/c/ctxsw_cost.c`. 먼저 직접 짜 보고 비교한다.

```bash
# macOS (로컬)
cc -Wall -O2 -o /tmp/syscall_cost ch07-packages-and-modules/ostep/examples/c/syscall_cost.c && /tmp/syscall_cost
cc -Wall -O2 -o /tmp/ctxsw_cost   ch07-packages-and-modules/ostep/examples/c/ctxsw_cost.c   && /tmp/ctxsw_cost

# Linux (bh_dev, 접속·사용 규칙은 ~/.claude/test-server.md): 한 코어에 묶어서 다시
taskset -c 0 /tmp/ctxsw_cost
```

**결과는 환경 의존이다.** CPU 모델, OS 버전, 전원 모드, 다른 부하, Spectre/Meltdown 완화 설정에 따라 몇 배씩 달라진다. 숫자 하나가 아니라 여러 번 돌린 범위와 경향을 기록하라.

## Rust 확장 과제

같은 측정을 Rust std로 해 보라(외부 crate 없이).

- 시간: `std::time::Instant::now()`, `elapsed().as_nanos()`
- system call: `std::process::id()`는 매번 system call일까? (OS·std 구현에 따라 다르다. 측정해 보고 C의 `getppid()`와 비교) 0바이트 read는 `std::fs::File::open("/dev/null")` + `std::io::Read::read(&mut f, &mut [])` — 빈 버퍼 read가 실제로 커널에 들어가는지도 확인 거리다(std가 빈 버퍼면 바로 0을 돌려줄 수도 있다).
- context switch: `std::process::Command`로 자식을 띄우고 stdin/stdout 파이프로 핑퐁(12장 이후 권장).

생각할 것: Rust의 함수 호출·모듈 경계는 비용이 거의 0이다. system call 경계는 왜 수백 ns인가?

풀이: `../answers/homework.md`
