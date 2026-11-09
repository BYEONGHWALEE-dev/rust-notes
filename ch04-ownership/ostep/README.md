# OSTEP 14장 × Rust 4장 — malloc/free 버그와 소유권

## 다룰 장

| 항목 | 내용 |
|---|---|
| OSTEP 장 | 14. Interlude: Memory API |
| 로컬 PDF 쪽 | 141~151 (`Operating Systems - Three Easy Pieces.pdf`, v0.91) |
| 공식 무료 PDF | <https://pages.cs.wisc.edu/~remzi/OSTEP/vm-api.pdf> (목차: <https://pages.cs.wisc.edu/~remzi/OSTEP/>) |

> 로드맵에서 OSTEP 14장은 2단계(스마트 포인터·unsafe ↔ OSTEP 13~20장) 범위다. 그래도 14장의 핵심인 "malloc/free를 잘못 쓰는 일곱 가지 방법"은 Rust 4장 소유권이 **정확히 막으려고 만든 버그 목록**이라 여기에 미리 둔다. 2단계에서 OSTEP 13·15장(주소 공간, address translation)을 볼 때 이 장을 다시 열어 `brk`/`mmap` 부분(14.5)을 이어 읽으면 된다.

## 왜 Rust 4장과 묶나

- OSTEP 14.4의 버그는 전부 "**누가, 언제** free하나"를 사람이 틀려서 생긴다. Rust 소유권은 이 질문에 규칙으로 답한다: 힙 블록마다 소유자는 하나, 소유자가 스코프를 벗어나면 drop(= free)이 한 번 불린다.
- move는 "free 책임의 이전"이다. 그래서 move된 변수를 다시 쓰면(double free, use-after-free 후보) 컴파일 에러가 된다.
- 참조(`&`)는 free 책임 없이 빌리는 것이고, borrow checker는 참조가 소유자보다 오래 살지 못하게 해서 dangling pointer를 막는다.
- 단, Rust도 **leak은 막지 않는다**(`std::mem::forget`, `Box::leak`, `Rc` 순환 참조는 safe다). 메모리 안전성의 범위는 "해제된/할당 안 된 메모리 접근 없음"이지 "반드시 해제"가 아니다.

## 읽기 포인트

| 절 | 꼭 잡을 개념 |
|---|---|
| 14.1 Types of Memory | **stack memory**(automatic: 컴파일러가 함수 진입·반환 때 알아서 잡고 푼다) vs **heap memory**(프로그래머가 명시적으로 잡고 푼다). `int *x = malloc(...)`은 한 줄에 둘 다 있다: 포인터 `x`는 스택, 가리키는 곳은 힙. Rust `String`의 (ptr, len, cap)이 스택, 내용이 힙인 것과 같은 그림. |
| 14.2 malloc() | 크기를 바이트로 받아 성공 시 포인터, 실패 시 NULL. `sizeof`는 컴파일 타임 연산자라서 **포인터 변수에 쓰면 배열 크기가 아니라 포인터 크기**(8)가 나온다. 문자열은 `strlen(s) + 1`. `void *` 캐스팅은 정확성과 무관하다. |
| 14.3 free() | 인자는 malloc이 돌려준 포인터 하나. **크기를 넘기지 않는다** → allocator가 블록 크기를 따로 기억한다. 할당보다 "언제·어떻게·해야 하는지 판단"이 어렵다. |
| 14.4 Common Errors | 컴파일러가 아무 말 안 하는 일곱 가지: Forgetting To Allocate(segfault) / Not Allocating Enough(**buffer overflow**, 보안 취약점의 원천) / Forgetting to Initialize(**uninitialized read**) / Forgetting To Free(**memory leak**, 장기 실행 프로그램·OS 자신에 치명적) / Freeing Before Done(**dangling pointer**) / Freeing Repeatedly(**double free**, 결과 미정의) / Calling free() Incorrectly(**invalid free**). TIP: "컴파일됐다·돌았다 ≠ 올바르다". ASIDE: 프로세스가 끝나면 OS가 주소 공간 전체를 회수하므로 짧은 프로그램의 leak은 실제 피해가 없다 — 메모리 관리는 **OS 수준과 프로세스 내부(heap) 두 단계**다. |
| 14.5 Underlying OS Support | malloc/free는 system call이 아니라 **library call**. allocator는 `brk`/`sbrk`(program break 이동)나 `mmap`(anonymous 영역)으로 OS에서 큰 덩어리를 받아 잘게 나눠 준다. 직접 `brk`를 부르지 말 것. xv6 포팅 때 커널 allocator(`kalloc`)를 만들면 이 구조가 다시 나온다. |
| 14.6 Other Calls | `calloc`(0으로 채움 → uninitialized read 방지), `realloc`(더 큰 블록 할당 + 복사 + 새 포인터 반환 → 예전 포인터는 무효). Rust의 `vec![0; n]`, `Vec::push`의 재할당과 대응. |

## 세션 진행안

### 세션 1 — 일곱 가지 버그를 C로 터뜨리기 (약 60분)

1. **범위**: OSTEP 14.1~14.4, Rust 4.1 "소유권이 뭔가요?"
2. **설명**: `examples/c/mem_bugs.c`를 모드별로 그냥 실행 → ASan으로 실행해 비교. "그냥 실행에서 멀쩡했던 것"을 표시해 둔다. 이어 `examples/heap-lifecycle`로 Rust에서 free가 언제 찍히는지 본다.
3. **문제**: q01(dangling), q02(double free), q03(1바이트 모자란 malloc), q05(capacity와 초기화)
4. **피드백**: `answers/`로 채점, "내 풀이 기록" 채우기.
5. **3줄 요약**: 아래 칸.

### 세션 2 — 소유권으로 free 시점 추론하기 (약 45분)

1. **범위**: OSTEP 14.5~14.6, Rust 4.2 "참조와 대여"
2. **설명**: `examples/bug-catalog`에서 주석 처리한 줄을 하나씩 풀어 에러 코드를 확인한다(E0381, E0382, E0597).
3. **문제**: q04(drop 순서), q06(strdup·concat 구현), `homework/`의 Q5~Q8
4. **피드백**: `answers/q04.md`의 표로 move/shadowing/역순 drop을 점검.
5. **3줄 요약**: 아래 칸.

## 예제

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [c/mem_bugs.c](examples/c/mem_bugs.c) | OSTEP 14.4 일곱 버그를 모드별로 재현 (UB, 결과 비결정적) | `cc -Wall -g -o /tmp/mb examples/c/mem_bugs.c && /tmp/mb small` / ASan: `cc -Wall -g -fsanitize=address -o /tmp/mba examples/c/mem_bugs.c && /tmp/mba small` | 아래 "실행함" 표 |
| [heap-lifecycle](examples/heap-lifecycle) | `Drop`으로 free 시점을 출력: 스코프 끝, move, 반환, 참조, `drop()` (뒤 장 미리 보기: struct·Drop) | `cd examples/heap-lifecycle && cargo run` | `malloc(16) -> a` … `free(a) [16 bytes]` … `main 끝` 다음 `free(c) [8 bytes]` (미실행) |
| [bug-catalog](examples/bug-catalog) | 일곱 버그 각각의 Rust 대응. 주석을 풀면 E0381/E0382/E0597 | `cd examples/bug-catalog && cargo run` | `1) dst = hello` … `7) tail.len() = 50 (…)` (미실행) |

### mem_bugs.c 실행 결과 (실행함(clang, macOS arm64, Apple clang 16.0.0))

| 모드 | OSTEP 14.4 | 그냥 실행 | `-fsanitize=address` |
|---|---|---|---|
| `noalloc` | Forgetting To Allocate | SIGSEGV(종료 139) | `SEGV on unknown address 0x000000000000`, WRITE, `_platform_memmove`(strcpy 내부) |
| `small` | Not Allocating Enough | `dst=hello` **멀쩡해 보임**(종료 0) | `heap-buffer-overflow`, `WRITE of size 6`, `0 bytes after 5-byte region` |
| `uninit` | Forgetting to Initialize | `sum = 0` (우연) | `sum = -84215048` — ASan은 uninitialized read를 **보고하지 않는다**(MemorySanitizer 영역). 대신 새 블록을 쓰레기 패턴으로 채워 버그를 드러낸다 |
| `leak` | Forgetting To Free | 정상 종료 | ASan leak 검사는 macOS에서 미지원. `leaks --atExit -- /tmp/mb leak` → `2 leaks for 224 total leaked bytes` (3개 중 2개만 탐지, homework 풀이 참고) |
| `dangling` | Freeing Before Done | `*p after free = 7` — free한 칸이 `q`로 **즉시 재사용**되어 42 대신 7 | `heap-use-after-free`, `READ of size 4`, free·할당 위치 스택 |
| `double` | Freeing Repeatedly | 메시지 없이 SIGABRT(종료 134) | `attempting double-free` |
| `badfree` | Calling free() Incorrectly | 메시지 없이 SIGABRT(종료 134) | `attempting free on address which was not malloc()-ed`, `200 bytes inside of 400-byte region` |

요지: 일곱 개 모두 `-Wall`로도 **경고 0개**로 컴파일됐다. 그냥 실행에서 7개 중 4개(small, uninit, leak, dangling)는 죽지 않았다. ASan은 uninit·leak을 뺀 5개를 줄 번호와 함께 잡았다. Rust에서는 noalloc·uninit·dangling·double·badfree가 **컴파일 에러 또는 표현 불가**, small은 **panic**으로 바뀐다. leak만 Rust도 보장하지 않는다(다만 스코프 기반 drop 덕분에 실수로 빠뜨리기 어렵다).

> 참고: 이 Mac에서 `-g`로 빌드한 ASan 바이너리가 리포트 도중 `atos`(심볼 해석)에서 멈춘 적이 있다. 그럴 때는 `ASAN_OPTIONS=symbolize=0`을 앞에 붙인다.

## 문제

| 문제 | 유형 | 난이도 | OSTEP 절 |
|---|---|---|---|
| [q01_dangling.rs](problems/q01_dangling.rs) | 컴파일될까?(C 대응) | ★☆☆ | 14.4 dangling pointer |
| [q02_double_free.rs](problems/q02_double_free.rs) | 컴파일될까?(C 대응) | ★☆☆ | 14.4 double free |
| [q03_too_small.c](problems/q03_too_small.c) | 출력 예측(C 대응, clang 실행) | ★★☆ | 14.4 buffer overflow |
| [q04_drop_order.rs](problems/q04_drop_order.rs) | 출력 예측 | ★★★ | 14.3 free 시점 |
| [q05_capacity.rs](problems/q05_capacity.rs) | 출력 예측 | ★★☆ | 14.4 uninitialized read, 14.6 calloc |
| [q06_dup.rs](problems/q06_dup.rs) | 구현 | ★★☆ | 14.2 `strlen(s) + 1` |

실행: `cd problems && rustc --edition 2021 q01_dangling.rs` (Rust), `cc -Wall -o /tmp/q03 q03_too_small.c && /tmp/q03` (C). 정답은 `answers/qNN.md`, Homework는 `homework/README.md` → `answers/homework.md`.

## 3줄 요약

1. 
2. 
3. 
