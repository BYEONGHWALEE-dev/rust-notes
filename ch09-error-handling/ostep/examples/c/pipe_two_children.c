// OSTEP 5.4 (pipe() 설명), 5장 Homework 질문 8과 같은 개념의 자체 예제
// 자식 1의 stdout을 pipe의 쓰기 끝에, 자식 2의 stdin을 읽기 끝에 붙인다 = 셸의 `echo one two three | wc -w`
// 컴파일·실행: cc -Wall -o /tmp/pipe_two_children pipe_two_children.c && /tmp/pipe_two_children
#include <stdio.h>
#include <stdlib.h>
#include <sys/wait.h>
#include <unistd.h>

int main(void) {
    int fds[2]; // fds[0] = 읽기 끝, fds[1] = 쓰기 끝
    if (pipe(fds) < 0) {
        perror("pipe");
        return 1;
    }

    pid_t writer = fork();
    if (writer < 0) { perror("fork"); return 1; }
    if (writer == 0) {
        dup2(fds[1], STDOUT_FILENO);
        close(fds[0]);
        close(fds[1]);
        execlp("echo", "echo", "one", "two", "three", (char *)NULL);
        perror("execlp echo");
        _exit(127);
    }

    pid_t reader = fork();
    if (reader < 0) { perror("fork"); return 1; }
    if (reader == 0) {
        dup2(fds[0], STDIN_FILENO);
        close(fds[0]);
        close(fds[1]);
        execlp("wc", "wc", "-w", (char *)NULL);
        perror("execlp wc");
        _exit(127);
    }

    // 부모가 쓰기 끝을 닫지 않으면 wc는 EOF를 영원히 못 받아 끝나지 않는다.
    close(fds[0]);
    close(fds[1]);

    int status;
    waitpid(writer, &status, 0);
    printf("parent: writer exited %d\n", WEXITSTATUS(status));
    waitpid(reader, &status, 0);
    printf("parent: reader exited %d\n", WEXITSTATUS(status));
    return 0;
}
