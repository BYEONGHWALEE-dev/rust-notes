# OSTEP 5장 Homework 풀이

> 검증: 질문 1, 2, 5, 7은 실행함(clang, macOS). 나머지는 설명만. fork.py는 실행하지 않았다 → **`python3 fork.py -s <seed> -c`로 확인할 것**.

## 질문 1 — fork 후 변수

```c
int x = 100;
pid_t rc = fork();
if (rc == 0) { printf("child: x=%d\n", x); x = 1; printf("child: after change x=%d\n", x); exit(0); }
wait(NULL);
printf("parent: x=%d\n", x); x = 2; printf("parent: after change x=%d\n", x);
```

실행 결과:

```text
child: x=100
child: after change x=1
parent: x=100
parent: after change x=2
```

자식은 fork 시점 부모 메모리의 **사본**을 갖는다(실제로는 copy-on-write라 쓸 때 복사). 이후 서로의 변경은 보이지 않는다. 같은 실험을 스레드로 하면 메모리를 공유하므로 반대 결과가 된다. Rust는 그 공유를 `Arc<Mutex<T>>` 같은 타입 없이는 컴파일하지 않는다(16장).

## 질문 2 — fork 후 같은 fd에 쓰기

```c
int fd = open("hw2.out", O_CREAT | O_WRONLY | O_TRUNC, 0644);
pid_t rc = fork();
const char *msg = rc == 0 ? "child\n" : "parent\n";
for (int i = 0; i < 3; i++) write(fd, msg, strlen(msg));
if (rc == 0) exit(0);
wait(NULL);
printf("offset after both: %lld\n", (long long)lseek(fd, 0, SEEK_CUR));
```

실행 결과:

```text
offset after both: 39        # 7*3 + 6*3 = 39
$ cat hw2.out
parent
parent
parent
child
child
child
```

둘 다 같은 fd를 쓸 수 있다. fork는 fd 테이블을 복사하지만 두 fd는 커널의 **같은 open file table 항목**을 가리켜 offset을 공유한다. 그래서 서로 덮어쓰지 않고 이어 붙는다. 순서(부모 먼저/자식 먼저, 섞임)는 스케줄링에 따라 **비결정적**이다. 이번 실행에서는 부모가 먼저 썼다.

## 질문 3 — wait 없이 자식 먼저

`sleep`으로 부모를 늦추는 것은 확률을 높일 뿐 보장이 아니다. 보장하려면 동기화가 필요하다: pipe를 만들고 자식이 "hello"를 찍은 뒤 pipe에 1바이트를 쓰고, 부모는 그 바이트를 `read`(block)한 다음 "goodbye"를 찍는다. 또는 signal(`kill(getppid(), SIGUSR1)` + 부모 `sigsuspend`). 동시성 장(OSTEP 30장 condition variable)에서 같은 문제를 다시 만난다.

## 질문 4 — exec 변형이 많은 이유

이름 규칙: `l` = 인자를 가변 인자 리스트로, `v` = 배열(vector)로, `p` = PATH에서 프로그램 탐색, `e` = 환경 변수 배열을 직접 넘김, `P`(macOS/BSD) = 탐색 경로를 인자로 넘김. 시스템 콜은 사실상 `execve` 하나이고 나머지는 libc 편의 함수다. C에는 기본 인자·오버로딩이 없어 조합마다 함수를 만들었다. Rust `Command`는 `.arg/.args`, `.env/.env_clear`, 이름에 `/`가 없으면 PATH 탐색, 이런 식으로 builder 메서드로 조합한다.

## 질문 5 — wait의 반환값, 자식에서 wait

```c
pid_t rc = fork();
if (rc == 0) { pid_t w = wait(NULL); printf("child: wait returned %d errno=%d (%s)\n", (int)w, errno, strerror(errno)); exit(0); }
pid_t w = wait(NULL);
printf("parent: fork returned %d, wait returned %d\n", (int)rc, (int)w);
```

실행 결과(pid는 매번 다름):

```text
child: wait returned -1 errno=10 (No child processes)
parent: fork returned 22708, wait returned 22708
```

`wait`는 끝난 자식의 pid를 돌려준다. 자식이 없는 프로세스에서 부르면 바로 -1, errno = ECHILD(macOS에서 10). Rust로 보면 `Err(io::Error)`이고 `raw_os_error()`가 `Some(10)`인 경우다.

## 질문 6 — waitpid

`waitpid(pid, &status, options)`는 특정 자식 하나를 기다린다. 자식이 여럿일 때 순서를 정해 거두거나, `WNOHANG`으로 block하지 않고 상태만 확인할 때(셸의 백그라운드 작업 관리) 쓴다. Rust의 `Child::wait()`는 그 `Child`의 pid로 `waitpid`를 부르고, `Child::try_wait()`가 `WNOHANG`에 해당한다(`io::Result<Option<ExitStatus>>`).

## 질문 7 — 자식이 stdout을 닫은 뒤 printf

```c
if (rc == 0) {
    close(STDOUT_FILENO);
    int n = printf("child: can you see me?\n");
    int f = fflush(stdout);
    fprintf(stderr, "child(stderr): printf returned %d, fflush returned %d\n", n, f);
    exit(0);
}
```

실행 결과:

```text
child(stderr): printf returned 23, fflush returned -1
parent: done
```

아무것도 찍히지 않는다. `printf`는 버퍼에 넣었을 뿐이라 23(글자 수)을 돌려 "성공"처럼 보이고, 실제 `write(1, ...)`는 `fflush`나 종료 때 EBADF로 실패한다. 에러가 늦게, 다른 곳에서 드러나는 전형적인 예다. 부모의 stdout은 별개 fd라 영향이 없다.

## 질문 8 — 두 자식을 pipe로 연결

`examples/c/pipe_two_children.c` 참고(실행함, 출력 `       3`). Rust 버전은 `examples/command-redirect-pipe`와 `problems/q06_pipeline.rs`.

## fork.py

시뮬레이터는 실행하지 않았다. 풀이 요령:

- 동작 목록을 위에서부터 하나씩 적용하며 트리를 다시 그린다. fork는 자식 노드를 붙이고, exit는 노드를 지운다.
- 지워진 노드의 자식은 기본 설정에서 루트(init 역할) 아래로 옮겨진다(re-parenting). 이 동작을 바꾸는 옵션이 있으니 `-h`로 확인할 것.
- 트리를 맞히면 `-c`로 확인할 것.
