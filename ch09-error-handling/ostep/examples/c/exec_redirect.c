// OSTEP 5.3 exec(), 5.4 Why? Motivating The API (그림 5.4 리다이렉션과 같은 개념의 자체 예제)
// fork와 exec 사이에서 자식이 stdout(fd 1)을 닫고 파일을 열면, 새 파일이 가장 낮은 빈 번호인 1을 받는다.
// 그래서 exec된 프로그램은 아무것도 모른 채 파일에 출력한다. 셸의 `echo hello > out.txt`가 이렇게 동작한다.
// 마지막에는 없는 프로그램을 exec해서 -1/errno 에러 경로를 본다.
// 컴파일·실행: cc -Wall -o /tmp/exec_redirect exec_redirect.c && /tmp/exec_redirect
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

#define OUT "exec_redirect.out"

static int run_child_to_file(char *const argv[]) {
    pid_t rc = fork();
    if (rc < 0) {
        perror("fork");
        return -1;
    }
    if (rc == 0) {
        close(STDOUT_FILENO);
        int fd = open(OUT, O_CREAT | O_WRONLY | O_TRUNC, 0644);
        if (fd < 0) {
            perror("open");
            _exit(127);
        }
        execvp(argv[0], argv);
        // exec는 성공하면 돌아오지 않는다. 여기 왔다면 실패다.
        // stdout은 이미 파일이므로 에러는 stderr로 낸다.
        fprintf(stderr, "child: execvp(%s) failed: errno=%d (%s)\n", argv[0], errno, strerror(errno));
        _exit(127);
    }
    int status;
    if (waitpid(rc, &status, 0) < 0) {
        perror("waitpid");
        return -1;
    }
    return WIFEXITED(status) ? WEXITSTATUS(status) : -1;
}

int main(void) {
    char *ok[] = {"echo", "hello", "from", "exec", NULL};
    int code = run_child_to_file(ok);
    printf("parent: echo exited with %d\n", code);

    char buf[128] = {0};
    int fd = open(OUT, O_RDONLY);
    if (fd < 0) {
        perror("open " OUT);
        return 1;
    }
    ssize_t n = read(fd, buf, sizeof(buf) - 1);
    close(fd);
    printf("parent: %s contains: %s", OUT, n > 0 ? buf : "(empty)\n");

    char *bad[] = {"no-such-program-xyz", NULL};
    code = run_child_to_file(bad);
    printf("parent: no-such-program exited with %d\n", code);
    unlink(OUT);
    return 0;
}
