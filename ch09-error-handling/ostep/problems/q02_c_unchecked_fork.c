// 문제 q02 — 유형: C 대응 | 난이도: ★★☆ | OSTEP 5.1 fork(), 5.2 wait(), 5.5 Process Control (kill)
// 질문: 아래 C 코드는 fork의 반환값이 -1인 경우를 검사하지 않는다.
//   (1) 프로세스 수 한도(ulimit -u)에 걸려 fork가 -1을 돌려주면, 원래 코드의 kill(pid, SIGTERM)은 무슨 일을 하나?
//       (man 2 kill에서 pid가 -1일 때의 뜻을 찾아라.) waitpid(pid, ...)는?
//   (2) C의 "-1 + errno" 관례가 이런 버그를 왜 쉽게 만드나?
//   (3) 같은 일을 Rust std::process::Command로 쓰면 이 버그가 왜 컴파일 단계에서 막히나? Rust 코드를 써 보라.
// 확인: cc -Wall -o /tmp/q02 q02_c_unchecked_fork.c && /tmp/q02
//   (안전을 위해 실제 kill 대신 printf로 바꿔 두었다. 절대 kill(-1, ...)을 실험하지 마라.)
#include <signal.h>
#include <stdio.h>
#include <sys/wait.h>
#include <unistd.h>

int main(void) {
    pid_t pid = fork(); // 반환값 검사 없음
    if (pid == 0) {
        pause(); // 자식: signal이 올 때까지 대기
        _exit(0);
    }
    // 부모: 자식을 정리한다
    printf("parent would call kill(%d, SIGTERM)\n", (int)pid); // 원래 코드: kill(pid, SIGTERM);
    kill(pid, SIGTERM); // 정상 경로에서는 자식 하나에게만 간다
    int status;
    pid_t w = waitpid(pid, &status, 0);
    printf("waitpid returned %s, child killed by signal %d\n", w == pid ? "the child pid" : "something else",
           WIFSIGNALED(status) ? WTERMSIG(status) : 0);
    return 0;
}
