# OSTEP 5장 Homework — 코드 과제 + fork.py 시뮬레이터

풀이와 실행 결과는 [`../answers/homework.md`](../answers/homework.md).

## 1. 코드 과제 (원문 5장 Homework (Code), 질문 요지)

C로 짜서 `cc -Wall -o /tmp/hwN hwN.c && /tmp/hwN`으로 돌린다. 각 질문 옆에 Rust로 같은 실험을 할 수 있는지 적어 두었다.

| # | 질문 요지 | Rust std로? |
|---|---|---|
| 1 | fork 전에 변수 x = 100. 자식에서 x는? 부모와 자식이 각자 x를 바꾸면? | 불가(fork 없음). 프로세스 대신 `std::thread`(16장)로 같은 실험을 하면 결과가 정반대다 |
| 2 | `open`한 뒤 fork. 부모와 자식이 같은 fd를 쓸 수 있나? 동시에 쓰면? | 불가. 대신 `File::try_clone()`(dup)으로 offset 공유를 볼 수 있다(12장 ostep 예제) |
| 3 | 자식은 "hello", 부모는 "goodbye". `wait` 없이 자식이 항상 먼저 찍게 할 수 있나? | `Command`로 띄운 자식의 stdout을 pipe로 받아 읽은 뒤 찍으면 된다 |
| 4 | fork 후 exec 계열로 `/bin/ls` 실행. `execl/execle/execlp/execv/execvp/execvP`를 다 써 보라. 왜 이렇게 많나? | `Command::new("ls")` 하나. 인자·환경·경로 탐색을 builder 메서드로 나눴다 |
| 5 | 부모에서 `wait`. `wait`는 무엇을 돌려주나? 자식에서 `wait`하면? | `Child::wait()` → `io::Result<ExitStatus>` |
| 6 | 5를 `waitpid`로. `waitpid`는 언제 유용한가? | `Child` 값 하나가 특정 자식 = `waitpid(pid)` |
| 7 | 자식이 stdout을 닫은 뒤 `printf`하면? | `Command::stdout(Stdio::null())`이 비슷한 효과 |
| 8 | 자식 둘을 만들고 `pipe`로 한쪽 stdout을 다른 쪽 stdin에 연결하라 | `Stdio::piped()` + `Stdio::from(ChildStdout)` (problems/q06) |

## 2. fork.py 시뮬레이터

이 레포가 쓰는 PDF(0.91판) 5장 Homework는 코드 과제만 있다. 최신 ostep-homework 레포의 5장 폴더에는 프로세스 트리를 맞혀 보는 `fork.py`(와 `generator.py`)가 있다. 폴더 이름과 옵션은 **레포에서 확인**한다.

```sh
git clone https://github.com/remzi-arpacidusseau/ostep-homework
cd ostep-homework/cpu-api     # 5장(Process API) 폴더. 이름이 다르면 README에서 확인
python3 fork.py -h             # 옵션 확인
python3 fork.py -s 10          # 무작위 fork/exit 동작을 보고 각 단계의 프로세스 트리를 손으로 그린다
python3 fork.py -s 10 -c       # -c: 정답 트리 출력
```

연습 방법: `-c` 없이 돌려 "a forks b", "b EXITS" 같은 동작 목록을 보고 매 단계 트리를 종이에 그린 다음 `-c`로 맞춘다. 부모가 먼저 exit하면 자식이 누구의 자식이 되는지(re-parenting, 보통 init) 옵션을 찾아 바꿔 본다.

## 확장 과제: Rust로 fork.py 일부 짜 보기

fork.py의 "트리 상태 갱신" 부분은 Rust 8~9장 문법으로 짤 수 있다.

- `struct Proc { name: String, parent: Option<usize>, alive: bool }`를 `Vec<Proc>`에 두고, `fn fork(&mut self, parent: &str, child: &str) -> Result<(), String>`과 `fn exit(&mut self, name: &str) -> Result<(), String>`을 만든다.
- 없는 프로세스를 fork/exit하려 하면 `Err`를 돌려준다(C라면 -1).
- exit한 프로세스의 자식은 루트(`a`, init 역할)의 자식으로 옮긴다.
- 트리를 들여쓰기로 출력하고 fork.py `-c` 출력과 비교한다.
