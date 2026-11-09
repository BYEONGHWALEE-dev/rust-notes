# 4.1~4.3 관찰 과제 풀이

> 검증: Q1~Q3은 실행함(clang, macOS arm64, Apple clang 16.0.0). Q4·Q5와 Rust 확장 과제는 미실행.

## Q1·Q2. 주소 공간 관찰

`addr_space a b c`를 두 번 실행한 결과(일부):

```text
pid                 : 30036 (부모 30031)
code   &main        : 0x10205bbc8
data   &initialized : 0x102060000
bss    &zeroed      : 0x102060004 (값 0, OS가 0으로 채워 줌)
heap   malloc()     : 0x127606280
stack  &local       : 0x16dda677c
stack  &argc        : 0x16dda6788 (main 매개변수. 값은 OS가 준 argc=4)
       argv[1]      : 0x16dda71b5 "a"
---- 두 번째 실행
code   &main        : 0x1022dbbc8
data   &initialized : 0x1022e0000
heap   malloc()     : 0x126606280
stack  &local       : 0x16db2677c
```

- **ASLR** 때문에 절대 주소는 바뀐다. 하지만 code와 data의 거리(0x4438)처럼 **같은 실행 파일 안의 상대 위치**는 그대로다. 실행 파일이 통째로 한 덩어리로 옮겨지기 때문이다.
- 순서는 code(0x102…) < data(0x102…, code 바로 뒤) < heap(0x127…) < stack(0x16d…)으로 그림 4.1과 같은 방향이다. 다만 실제 주소 공간은 64비트라 구역 사이 간격이 수백 MB~GB로 매우 넓고, heap은 여러 구역(malloc zone)으로 나뉜다. 그림 4.1은 개념도다.
- `argv` 문자열이 `&local`보다 **높은 주소**에 있다: OS가 스택 꼭대기에 인자를 먼저 넣고 그 아래에서 main의 스택 프레임이 시작한다(4.3 "initialize the stack with arguments").
- 초기화 안 한 전역 `zeroed_global`은 0이다. bss 구역은 OS가 0으로 채운 페이지로 준다. 반대로 malloc 메모리는 0이라는 보장이 없다(4장 ostep, OSTEP 14.4).

## Q3. 기본 fd

```text
fd 0                : 열림
fd 1                : 열림
fd 2                : 열림
fd 3                : 닫힘
```
OSTEP 4.3대로 stdin·stdout·stderr 세 개가 열린 채로 시작한다(셸이 물려준다).

## Q4. ps의 stat (미실행 — 직접 확인)

macOS·Linux `ps`의 첫 글자: `R` = running 또는 runnable(실행 가능), `S` = sleeping(짧게 잠든 상태, 이벤트 대기), `T` = stopped, `Z` = zombie. OSTEP 4.4 대응은 `R` ↔ Running·Ready(둘을 구분하지 않는다), `S` ↔ Blocked, `Z` ↔ 그림 4.5의 ZOMBIE. 셸은 입력을 기다리므로 보통 `S`(뒤의 `s`는 세션 리더 표시)다.

## Q5. 주소 공간 지도 (미실행 — 직접 확인)

macOS `vmmap`에서는 `__TEXT`(code, r-x), `__DATA`(static data, rw-), `MALLOC_*`(heap), `Stack`(stack) 구역을 찾으면 된다. Linux `/proc/<pid>/maps`에서는 실행 파일 이름이 붙은 `r-xp` 줄이 code, `[heap]`, `[stack]`이 각각 heap, stack이다.

## Rust 확장 과제 풀이 (미실행)

```rust
// Process에 stack_bytes: Vec<u8> 필드를 추가했다고 가정
let mut stack_bytes: Vec<u8> = Vec::new();
let mut sp = stack.end();
for arg in args {
    for b in arg.bytes() {
        stack_bytes.push(b);
    }
    stack_bytes.push(0); // C 문자열 끝 NUL
    sp -= arg.len() + 1;
}
// args = ["hello", "-v"] 이면 sp = 0x10000 - 9 = 0xfff7
```
실제 스택은 높은 주소에서 아래로 쌓이므로 바이트 순서까지 흉내 내려면 뒤에서부터 넣어야 한다. 여기서는 SP 계산만 맞춘다.
