# OSTEP 14장 Homework (Code) — 메모리 버그를 직접 만들고 도구로 잡기

원문 Homework는 시뮬레이터가 아니라 **직접 C 코드를 짜서 gdb·valgrind로 확인하는 코드 과제**다. 이 Mac(arm64 macOS)에는 valgrind·gdb가 없으므로 아래처럼 바꿔서 한다.

| 원문 도구 | 이 Mac에서 대신 쓸 것 |
|---|---|
| `gdb` | `lldb` (`lldb ./null` 후 `run`) |
| `valgrind --leak-check=yes` (메모리 오류) | `cc -g -fsanitize=address` (AddressSanitizer) |
| `valgrind --leak-check=yes` (leak) | `leaks --atExit -- ./prog` (macOS 내장. ASan의 leak 검사는 macOS에서 지원 안 됨) |

시뮬레이터 레포(`git clone https://github.com/remzi-arpacidusseau/ostep-homework`)에 이 장 폴더가 있는지는 레포에서 확인. 있어도 README뿐이고 코드는 직접 짜는 과제다.

## 질문 요지

1. `int` 포인터를 NULL로 두고 역참조하는 `null.c`를 만들어 실행하면 어떻게 되나?
2. `-g`로 컴파일해 디버거에서 `run` 하면 디버거가 무엇을 보여 주나?
3. 메모리 검사 도구(valgrind memcheck)로 돌리면 출력을 해석할 수 있나?
4. malloc하고 free하지 않는 프로그램: 실행하면? 디버거로 문제를 찾을 수 있나? leak 검사 도구로는?
5. `int` 100개짜리 배열 `data`를 malloc하고 `data[100] = 0`을 하면? 도구로 돌리면? 이 프로그램은 올바른가?
6. 배열을 할당 → free → 원소 하나를 출력하면? 실행되나? 도구로 돌리면?
7. 배열 중간을 가리키는 포인터처럼 "이상한 값"을 free에 넘기면? 도구가 있어야만 찾을 수 있나?
8. `realloc`으로 크기가 늘어나는 vector 구조를 만들어 보라. 성능은? 연결 리스트와 비교하면?
9. 디버거와 메모리 검사 도구 사용법을 더 공부하라.

## 실행법 (이 Mac 기준)

```bash
mkdir -p /tmp/hw14 && cd /tmp/hw14
# null.c 등을 직접 작성한 뒤
cc -Wall -g -o null null.c && ./null; echo "exit=$?"
cc -Wall -g -fsanitize=address -o null_asan null.c && ./null_asan
lldb ./null            # (lldb) run → 멈춘 위치·signal 확인 → (lldb) bt → quit
leaks --atExit -- ./leak
```

이미 만들어 둔 버그 모음 `../examples/c/mem_bugs.c`가 질문 1·4·5·6·7을 거의 다 덮는다. 먼저 직접 짜 보고, 막히면 비교한다.

## Rust 확장 과제

**질문 8을 Rust로**: `Vec<i32>`에 1..=20을 `push`하면서 `capacity()`가 바뀔 때마다 `len`과 `capacity`를 출력해 보라. C의 `realloc` 두 배 증가 전략과 같은 일을 `Vec`이 안에서 하고 있다는 것을 확인한다. (증가 규칙은 std 구현 세부라 버전마다 다를 수 있다. 출력이 C 결과 `4 → 8 → 16 → 32`와 같은지 비교만 해 보라.)

뼈대:

```rust
fn main() {
    let mut v: Vec<i32> = Vec::new();
    let mut last_cap = v.capacity();
    for i in 1..=20 {
        v.push(i);
        if v.capacity() != last_cap {
            // TODO: len, capacity 출력하고 last_cap 갱신
        }
    }
}
```

생각할 것: C에서는 `realloc`이 블록을 옮기면 **예전 포인터가 dangling**이 된다. Rust에서 `let first = &v[0]; v.push(99); println!("{first}");`가 컴파일되지 않는 이유(`E0502`)가 바로 이것이다.

풀이: `../answers/homework.md`
