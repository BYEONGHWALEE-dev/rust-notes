# OSTEP 4장(4.1~4.3) × Rust 5장 — 프로세스와 PCB를 struct로

## 다룰 장

| 항목 | 내용 |
|---|---|
| OSTEP 장 | 4. The Abstraction: The Process — 이 장에서는 4.1~4.3과 4.5의 그림 4.5(struct proc)만. 4.4~4.5 상태·자료구조는 [ch06 ostep](../../ch06-enums-and-match/ostep/README.md) |
| 로컬 PDF 쪽 | 46~50 (본문 4.1~4.3), 53 (그림 4.5) — `Operating Systems - Three Easy Pieces.pdf`, v0.91 |
| 공식 무료 PDF | <https://pages.cs.wisc.edu/~remzi/OSTEP/cpu-intro.pdf> (목차: <https://pages.cs.wisc.edu/~remzi/OSTEP/>) |

## 왜 Rust 5장과 묶나

- OSTEP 4.1은 프로세스를 **machine state의 목록**(주소 공간, 레지스터, PC·SP, 열린 파일)으로 정의한다. 관련 데이터를 이름 붙은 필드로 묶는 것이 바로 struct다.
- OS가 프로세스마다 들고 있는 PCB(Process Control Block)는 "C 구조체 하나"다(4.5 ASIDE). 그림 4.5의 `struct context`·`struct proc`을 Rust struct로 옮기면서 필드 타입·가변성·소유권을 다시 정한다.
- 메서드(`impl`)는 "PCB를 다루는 커널 함수"에 대응한다. `&self`(읽기)와 `&mut self`(상태 변경)가 갈려서 어느 함수가 PCB를 바꾸는지 시그니처에 드러난다.
- xv6 포팅 관점: `struct proc *parent` 같은 포인터 필드는 Rust에서 참조로 옮기기 어렵다(q05). pid·인덱스로 가리키는 습관을 여기서 들인다.

## 읽기 포인트

| 절 | 꼭 잡을 개념 |
|---|---|
| 도입 | 핵심 질문: CPU는 몇 개뿐인데 어떻게 무한히 많은 CPU가 있는 듯한 **illusion**을 주나 → **CPU 가상화**, **time sharing**(조금씩 돌아가며 쓰기). 대가는 성능. 반대 개념은 **space sharing**(디스크 블록처럼 공간을 나눠 주기). |
| 도입 TIP | **mechanism**(어떻게: context switch 같은 저수준 방법)과 **policy**(무엇을: 어떤 프로세스를 돌릴지 정하는 scheduling policy)를 분리한다. 모듈화의 한 형태. |
| 4.1 A Process | 프로세스 = 실행 중인 프로그램. 그 순간의 **machine state**: ① **address space**(코드·데이터가 있는 메모리) ② **registers** — 특히 **PC**(=IP, 다음 명령), **stack pointer**, **frame pointer** ③ I/O 정보(열린 파일 목록). |
| 4.2 Process API | 어느 OS든 있어야 할 인터페이스: **Create, Destroy, Wait, Miscellaneous Control**(suspend/resume), **Status**. 구체적인 UNIX API(fork/exec/wait)는 5장. |
| 4.3 Process Creation | ① 디스크의 code·static data를 주소 공간에 **load** (옛 OS는 **eagerly** 한 번에, 현대 OS는 **lazily** 필요할 때 — paging·swapping에서 다시) ② **run-time stack** 할당, `argc`/`argv`로 초기화 ③ **heap** 작게 할당(malloc으로 자람) ④ I/O 초기화: fd 0·1·2(stdin/stdout/stderr) ⑤ 진입점 `main()`으로 점프해 CPU를 넘긴다(방법은 6장 LDE). |
| 4.5 그림 4.5 | xv6 `struct context`(멈춘 프로세스의 레지스터 eip·esp·ebx… 저장 칸) + `struct proc`(mem·sz·kstack·state·pid·parent·chan·killed·ofile·cwd·context·tf). 이것이 PCB다. |

## 세션 진행안

### 세션 1 — 프로세스 = machine state, PCB = struct (약 60분)

1. **범위**: OSTEP 4 도입~4.2, 그림 4.5 / Rust 5.1~5.2(구조체 정의, 예제 프로그램)
2. **설명**: 그림 4.5의 C 구조체를 손으로 Rust로 옮겨 본 뒤 `examples/pcb-struct`와 비교. 튜플 구조체 `Pid(u32)`, `#[derive(Debug)]`의 `{:#?}`, struct update 문법 `..Context::zeroed()`을 확인. `state`가 정수라서 `42`가 들어가는 문제를 기록해 두고 6장으로 넘긴다.
3. **문제**: q01(가변성), q02(struct update와 부분 move), q05(부모 포인터)
4. **피드백**: `answers/`로 채점, "내 풀이 기록" 채우기.
5. **3줄 요약**: 아래 칸.

### 세션 2 — 프로그램이 프로세스가 되기까지 (약 60분)

1. **범위**: OSTEP 4.3, 그림 4.1 / Rust 5.3(메서드 문법)
2. **설명**: `examples/c/addr_space.c`로 실제 주소 공간을 찍고, `examples/process-creation`에서 같은 단계를 struct·메서드로 따라간다.
3. **문제**: q03(주소 배치 손 계산) → q04(같은 계산을 메서드로 구현), `homework/`
4. **피드백**: q03 답을 q04 assert로 확인.
5. **3줄 요약**: 아래 칸.

## 예제

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [pcb-struct](examples/pcb-struct) | 그림 4.5 `struct context`·`struct proc`의 Rust 버전. `Pid` 튜플 구조체, `&self`/`&mut self` 메서드로 레지스터 저장·복원, 정수 state의 약점 | `cd examples/pcb-struct && cargo run` | `Proc { name: "sh", … }` pretty debug 출력 후 `sh: state=RUNNABLE 열린 fd 3개, 부모가 init인가? true` / `switch: init(eip=0x1010, RUNNABLE) -> sh(eip=0x1000, RUNNING)` / `잘못된 상태: ???` (미실행) |
| [process-creation](examples/process-creation) | 4.3의 다섯 단계(load → stack → heap → fd → main 점프)를 `Program`·`Region`·`AddressSpace`·`Process`로 따라감. 주소가 어느 구역인지 판정, `..*parent`로 fork 흉내 | `cd examples/process-creation && cargo run` | `[1]`~`[5]` 단계, 구역 표(code `0x0..0x1800`, static data `0x1800..0x1c00`, heap `0x1c00..0x2c00`, stack `0xf000..0x10000`), `PC = 0x120, SP = 0x10000, argc = 2`, 주소 판정 4줄, `fork: pid 10 -> pid 11, 자식 PC = 0x120` (미실행) |
| [c/addr_space.c](examples/c/addr_space.c) | 실제 프로세스의 code·data·bss·heap·stack 주소, argv 위치, 기본 fd 0·1·2 | `cc -Wall -o /tmp/addr_space examples/c/addr_space.c && /tmp/addr_space a b c` | 실행함(clang, macOS arm64): `code &main : 0x10205bbc8` … `stack &local : 0x16dda677c`, `fd 0~2 열림, fd 3 닫힘`. 주소는 ASLR로 실행마다 다르다(`answers/homework.md`) |

## 문제

| 문제 | 유형 | 난이도 | OSTEP 절 |
|---|---|---|---|
| [q01_mut_pcb.rs](problems/q01_mut_pcb.rs) | 컴파일될까? | ★☆☆ | 4.5 PCB state 갱신 |
| [q02_fork_update.rs](problems/q02_fork_update.rs) | 컴파일될까? | ★★☆ | 4.2 Create (fork 미리 보기) |
| [q03_layout.md](problems/q03_layout.md) | 계산 | ★★☆ | 4.3, 그림 4.1 |
| [q04_aspace.rs](problems/q04_aspace.rs) | 구현 | ★★☆ | 4.3, 그림 4.1 |
| [q05_parent_ref.rs](problems/q05_parent_ref.rs) | 컴파일될까?(C 대응) | ★★☆ | 그림 4.5 `struct proc *parent` |

실행: `cd problems && rustc --edition 2021 q01_mut_pcb.rs`. 정답은 `answers/qNN.md`, 관찰 과제는 `homework/README.md` → `answers/homework.md`. process-run.py Homework는 ch06 ostep에 있다.

## 3줄 요약

1. 
2. 
3. 
