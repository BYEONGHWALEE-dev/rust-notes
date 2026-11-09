# OSTEP 5장 Interlude: Process API — Rust 9장(에러 처리)과 함께

## 다룰 OSTEP 장

| 장 | 영문 제목 | PDF 쪽(책 전체 PDF 기준) | 공식 무료 PDF |
|---|---|---|---|
| 5 | Interlude: Process API | 58–68 | https://pages.cs.wisc.edu/~remzi/OSTEP/cpu-api.pdf |

목차 페이지: https://pages.cs.wisc.edu/~remzi/OSTEP/

## 왜 Rust 9장과 묶나

- 프로세스 API(`fork`, `exec`, `wait`, `open`, `pipe`)는 C 시스템 콜 에러 관례(-1 반환 + `errno`)의 대표 사례다. Rust std는 같은 정보를 `io::Result<T>`로 돌려준다. 9장의 `Result`, `?`, `Box<dyn Error>`를 실제 OS 호출에 붙여 보기 좋다.
- 프로세스 실행에는 에러가 세 층(만들기 실패 / 실패 코드로 종료 / 출력이 이상함)이 있어서 "`Result`로 복구할 에러 vs `panic!`할 버그"를 고르는 연습이 된다.
- `wait`를 안 하면 zombie, pipe 끝을 안 닫으면 영원히 block. Rust에서는 ownership과 drop이 fd 수명을 정해 줘서 이런 실수 일부가 사라진다.

## 읽기 포인트

- **5.1 fork()**: 한 번 불러 두 번 반환. 부모는 자식 pid, 자식은 0, 실패하면 -1. 자식은 주소 공간·레지스터·fd 테이블의 사본을 갖고 fork 다음 줄부터 실행한다. 누가 먼저 도는지는 스케줄러 마음(비결정적).
- **5.2 wait()**: 자식이 끝날 때까지 부모를 block하고 끝난 자식의 pid를 돌려준다. 출력 순서를 결정적으로 만든다. 종료 상태는 `WIFEXITED/WEXITSTATUS` 매크로로 읽는다.
- **5.3 exec()**: 현재 프로세스의 코드·데이터를 새 프로그램으로 덮어쓴다. 새 프로세스를 만들지 않는다. 성공하면 돌아오지 않는다.
- **5.4 Why? Motivating The API**: fork와 exec를 나눈 이유 — 그 사이에서 자식이 fd를 바꿔 리다이렉션(`>`), pipe(`|`)를 구현할 수 있다. 새로 연 파일은 가장 낮은 빈 fd 번호를 받는다.
- **5.5 Other Parts of the API**: `kill`로 signal 보내기, `ps`, `top`, man page 읽기.
- 함께 볼 것: 0.91판 이후 판에는 "프로세스 제어와 사용자(signal, 슈퍼유저)" 절이 더 있다.

## Rust std에는 왜 fork가 없나

Rust std는 `fork`를 노출하지 않고 `std::process::Command`(spawn = 새 프로그램 실행)만 준다.

1. **이식성**: Windows에는 fork가 없다(`CreateProcess`로 새 프로그램만 띄운다). std는 모든 플랫폼에 같은 API를 주려 한다.
2. **멀티스레드 프로세스에서 위험**: fork는 호출한 스레드 하나만 복사한다. 다른 스레드가 쥐고 있던 lock(예: malloc 내부 lock)은 자식에서 영원히 잠긴 채 남는다. 그래서 POSIX는 fork 후 exec 전까지 async-signal-safe 함수만 쓰라고 한다. Rust 런타임·라이브러리는 내부적으로 스레드나 lock을 쓸 수 있어 "안전한" fork를 약속할 수 없다.
3. **소유권 모델과 충돌**: 메모리가 통째로 복사되면 같은 값의 소유자가 두 프로세스에 하나씩 생긴다. 버퍼가 두 번 flush되고(q01), `Drop`이 두 번 돌고(임시 파일을 두 번 지우는 등), 파일·소켓이 의도치 않게 공유된다.

`Command::spawn`은 Unix에서 내부적으로 `posix_spawn` 또는 fork + exec를 쓰고, 그 사이 위험한 구간은 std가 직접 관리한다. 꼭 fork가 필요하면 `libc` crate의 `libc::fork()`를 `unsafe`로 부르거나(19장 unsafe), `std::os::unix::process::CommandExt::pre_exec`(unsafe)로 fork와 exec 사이에 코드를 끼운다. xv6 포팅 로드맵에서는 커널 쪽 fork를 직접 구현하게 된다(사용자 프로그램 쪽 Rust std와 별개).

## 세션 진행안

### 세션 1 — fork·wait·exec와 -1/errno (5.1–5.3)
1. 범위: OSTEP 5.1–5.3, Rust 9.1–9.2.
2. 설명: fork의 세 반환값, wait의 역할, exec가 돌아오지 않는 이유. `examples/c/fork_wait.c`를 실행하고 `examples/command-status`, `examples/errno-and-result`와 나란히 읽는다.
3. 문제: q01(출력 예측, C), q02(C 대응), q03(컴파일될까?).
4. 피드백: `answers/`로 채점.
5. 3줄 요약.

### 세션 2 — 리다이렉션·pipe와 ? 전파 (5.4–5.5)
1. 범위: OSTEP 5.4–5.5, Rust 9.2(?)–9.3.
2. 설명: fork-exec 사이의 fd 조작. `examples/c/exec_redirect.c`, `examples/c/pipe_two_children.c` ↔ `examples/command-redirect-pipe`.
3. 문제: q04(고쳐 보세요), q05(출력 예측), q06(구현). 시간이 남으면 `homework/` 질문 1, 2, 7.
4. 피드백.
5. 3줄 요약.

## 예제

C 예제는 `cc -Wall -o /tmp/<이름> examples/c/<이름>.c && /tmp/<이름>`. Rust 예제는 `cd examples/<이름> && cargo run`.

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [c/fork_wait.c](examples/c/fork_wait.c) | fork 반환값 세 갈래, 자식의 변수 사본, `wait` + `WEXITSTATUS` | 위 C 명령 | 실행함(clang, macOS): `child: ... x=200` → `parent: child <pid> exited with code 42 ... x=100` |
| [c/exec_redirect.c](examples/c/exec_redirect.c) | fork-exec 사이 `close(1)` + `open` = `> 파일`. 없는 프로그램 exec → errno 2 | 위 C 명령 | 실행함: `hello from exec`가 파일에, `no-such-program exited with 127`. stdout을 pipe로 받으면 부모 출력이 버퍼에 있어 자식 stderr 줄이 먼저 보일 수 있다 |
| [c/pipe_two_children.c](examples/c/pipe_two_children.c) | `pipe` + `dup2`로 `echo one two three \| wc -w` | 위 C 명령 | 실행함: `       3` (macOS wc는 앞에 공백) |
| [command-status](examples/command-status) | `Command::spawn` + `Child::wait`, `ExitStatus::code()`/`signal()`, spawn 실패 = `Err(NotFound)` | `cargo run` | [output.txt](examples/command-status/output.txt) |
| [command-redirect-pipe](examples/command-redirect-pipe) | `Stdio::from(File)` 리다이렉션, `Stdio::piped()` 파이프, `output()` | `cargo run` | [output.txt](examples/command-redirect-pipe/output.txt) |
| [errno-and-result](examples/errno-and-result) | C의 -1/errno ↔ `io::Error`의 `raw_os_error()`/`kind()`, `?`로 전파 | `cargo run` | [output.txt](examples/errno-and-result/output.txt) |

> Rust 예제는 이 Mac에 Rust가 없어 실행하지 않았다. `output.txt`는 **예상 출력**이다.

## 문제

| 문제 | 유형 | 난이도 | OSTEP 절 | 정답 |
|---|---|---|---|---|
| [q01_fork_stdio_buffer.c](problems/q01_fork_stdio_buffer.c) | 출력 예측 (C) | ★★☆ | 5.1 | [q01](answers/q01.md) |
| [q02_c_unchecked_fork.c](problems/q02_c_unchecked_fork.c) | C 대응 | ★★☆ | 5.1, 5.2, 5.5 | [q02](answers/q02.md) |
| [q03_status_on_result.rs](problems/q03_status_on_result.rs) | 컴파일될까? | ★☆☆ | 5.2 + Rust 9.2 | [q03](answers/q03.md) |
| [q04_question_mark_conversion.rs](problems/q04_question_mark_conversion.rs) | 고쳐 보세요 | ★★☆ | 5.3 + Rust 9.2 | [q04](answers/q04.md) |
| [q05_exit_status_predict.rs](problems/q05_exit_status_predict.rs) | 출력 예측 | ★★☆ | 5.2, 5.5 | [q05](answers/q05.md) |
| [q06_pipeline.rs](problems/q06_pipeline.rs) | 구현 | ★★★ | 5.4 | [q06](answers/q06.md) |
| [homework](homework/README.md) | 코드 + 시뮬레이션 | ★★☆ | 5장 Homework | [homework](answers/homework.md) |

## 3줄 요약

1. 
2. 
3. 
