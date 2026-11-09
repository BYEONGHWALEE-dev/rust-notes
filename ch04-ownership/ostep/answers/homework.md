# OSTEP 14장 Homework 풀이

> 검증: 실행함(clang, macOS arm64, Apple clang 16.0.0, Apple M4 Pro). 직접 작성한 `null.c`, `hw5.c`~`hw8.c`를 scratchpad에서 빌드·실행한 결과다. 메모리 오류 프로그램은 UB라서 "그냥 실행" 결과는 환경마다 다를 수 있다. lldb는 비대화형 환경에서 attach가 멈춰 실행하지 못했다(직접 해 볼 것).

## Q1. NULL 역참조

```c
int *p = NULL; printf("%d\n", *p);
```
그냥 실행: 아무것도 못 찍고 **SIGSEGV, 종료 코드 139**(128 + 11). 0번지 페이지는 매핑되어 있지 않아 하드웨어(MMU)가 fault를 내고 OS가 프로세스를 죽인다. "segmentation fault"라는 이름의 유래는 OSTEP 16장(Segmentation)에서 나온다.

## Q2. 디버거

`lldb ./null` → `run` 하면 `stop reason = EXC_BAD_ACCESS (code=1, address=0x0)`와 함께 `null.c`의 해당 줄에서 멈춘다(`-g` 덕분에 소스 줄과 변수 이름이 보인다). `bt`로 호출 스택, `p p`로 포인터 값 0을 확인할 수 있다. — 이 환경에서는 미실행, 직접 확인할 것.

## Q3. 메모리 검사 도구 (valgrind 대신 ASan)

```text
ERROR: AddressSanitizer: SEGV on unknown address 0x000000000000 ...
The signal is caused by a READ memory access.
SUMMARY: AddressSanitizer: SEGV null.c:2 in main
```
주소 0을 **읽다가** 죽었고, 파일·줄이 찍힌다.

## Q4. free 누락 (leak)

- 그냥 실행: 아무 문제 없이 끝난다. 프로세스가 끝나면 OS가 주소 공간 전체를 회수하기 때문이다(OSTEP 14.4 ASIDE "Why no memory is leaked once your process exits").
- 디버거로는 찾기 어렵다. 크래시가 없으니 멈출 곳이 없다.
- `leaks --atExit -- ./mem_bugs leak` (100바이트 malloc을 3번 하고 free 안 함):
  ```text
  Process NNNN: 2 leaks for 224 total leaked bytes.
  1 (112 bytes) ROOT LEAK: <malloc in forget_to_free ...> [112]
  1 (112 bytes) ROOT LEAK: <malloc in forget_to_free ...> [112]
  ```
  관찰 두 가지: ① 100바이트 요청이 112바이트 블록(16바이트 단위 반올림)이다. ② 3개 중 **2개만** leak으로 잡혔다. 마지막 블록 주소가 스택이나 레지스터에 아직 남아 있어 "아직 참조 가능"으로 본 것이다. leak 검사기는 보수적(conservative) 스캐너라는 뜻이다.
- ASan의 leak 검사(`ASAN_OPTIONS=detect_leaks=1`)는 이 플랫폼에서 `detect_leaks is not supported on this platform`으로 거부됐다.

## Q5. `data[100] = 0`

- 그냥 실행: `data[100] = 0 done`, 종료 코드 0. **아무 일도 없어 보인다.**
- ASan:
  ```text
  ERROR: AddressSanitizer: heap-buffer-overflow ...
  WRITE of size 4 at 0x6140000001d0 thread T0
  0x6140000001d0 is located 0 bytes after 400-byte region [0x614000000040,0x6140000001d0)
  SUMMARY: AddressSanitizer: heap-buffer-overflow hw5.c:3 in main
  ```
- 올바른가? **아니다.** 400바이트 영역 바로 뒤(0 bytes after)에 4바이트를 썼다. 돌아갔다는 사실은 올바름의 증거가 아니다(OSTEP TIP "It compiled or it ran ≠ it is correct").
- Rust: `let mut data = vec![0i32; 100]; data[100] = 0;` → 런타임 panic `index out of bounds: the len is 100 but the index is 100`. 덮어쓰기 대신 멈춘다.

## Q6. free 후 읽기 (use-after-free)

- 그냥 실행: `data[5] = 0`, 종료 코드 0. 써 둔 값 5가 아니라 0이 나왔다. free된 블록을 allocator가 이미 자기 관리용으로 바꾼 것으로 보인다(비결정적).
- ASan:
  ```text
  ERROR: AddressSanitizer: heap-use-after-free ...
  READ of size 4 at 0x614000000054 thread T0
  0x614000000054 is located 20 bytes inside of 400-byte region ...
  SUMMARY: AddressSanitizer: heap-use-after-free hw6.c:3 in main
  ```
  20 bytes inside = `data[5]` (5 × 4바이트). 정확히 맞는다.
- Rust: `drop(data); println!("{}", data[5]);` → `E0382 borrow of moved value`. 컴파일 타임에 막힌다.

## Q7. 이상한 값을 free

- 그냥 실행: 메시지 없이 **SIGABRT, 종료 코드 134**. macOS allocator가 자기가 준 주소가 아님을 알아채고 abort한다.
- ASan:
  ```text
  ERROR: AddressSanitizer: attempting free on address which was not malloc()-ed: 0x614000000108
  0x614000000108 is located 200 bytes inside of 400-byte region ...
  SUMMARY: AddressSanitizer: bad-free ...
  ```
- 도구가 꼭 필요한가? 이 경우는 allocator가 스스로 죽여 줬지만 **"어디서, 왜"**는 알려 주지 않았다. ASan은 200 bytes inside(= `data + 50`)라는 원인까지 알려 준다. 다른 allocator에서는 조용히 heap이 망가질 수도 있다.
- Rust: 임의 주소를 free하는 safe API가 없다. `&data[50..]`는 빌린 슬라이스라 free 책임이 없다.

## Q8. realloc vector

직접 짠 `int` vector(cap 0 → 4에서 시작해 두 배씩)에 20개를 push, ASan 빌드로 실행:

```text
grow: cap 4
grow: cap 8
grow: cap 16
grow: cap 32
len=20 cap=32 sum=190
```
ASan 에러 없음.

- 성능: push 한 번의 **분할 상환(amortized) 비용이 O(1)**. 두 배씩 늘리면 n개 push 동안 복사 총량이 n + n/2 + n/4 + … < 2n이기 때문이다.
- 연결 리스트와 비교: 원소가 연속 메모리에 있어 순회가 캐시 친화적이고, 노드마다 malloc하지 않는다. 대신 중간 삽입은 O(n), realloc 순간에 블록이 이동할 수 있다.
- 함정: `int *first = &v.data[0];`을 잡아 둔 뒤 push로 realloc이 일어나면 `first`는 dangling. Rust의 `Vec`에서는 `&v[0]`을 들고 있는 동안 `v.push()`가 `E0502`(불변 대여 중 가변 대여)로 막힌다.

## Rust 확장 과제 풀이

```rust
fn main() {
    let mut v: Vec<i32> = Vec::new();
    let mut last_cap = v.capacity();
    for i in 1..=20 {
        v.push(i);
        if v.capacity() != last_cap {
            println!("len = {:2}, capacity = {}", v.len(), v.capacity());
            last_cap = v.capacity();
        }
    }
}
```
> 검증: 미실행. 현재 std 구현에서는 `i32`의 첫 할당 용량이 4라서 `4 → 8 → 16 → 32`가 나올 것으로 예상하지만, 증가 규칙은 공개 보장이 아니므로 직접 실행해 확인할 것.
