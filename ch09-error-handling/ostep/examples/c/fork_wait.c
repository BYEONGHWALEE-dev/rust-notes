// OSTEP 5.1 fork(), 5.2 wait() — 그림 5.1·5.2와 같은 개념의 자체 예제
// fork 반환값 세 갈래(-1 실패 / 0 자식 / 양수 = 자식 pid)와 wait로 받은 종료 상태(exit status)를 본다.
// 컴파일·실행: cc -Wall -o /tmp/fork_wait fork_wait.c && /tmp/fork_wait
#include <stdio.h>
#include <stdlib.h>
#include <sys/wait.h>
#include <unistd.h>

int main(void) {
    int x = 100;
    printf("parent before fork: pid=%d x=%d\n", (int)getpid(), x);
    fflush(stdout); // 버퍼에 남은 내용이 자식에게 복제되지 않게 비운다 (problems/q01 참고)

    pid_t rc = fork();
    if (rc < 0) {
        perror("fork"); // -1이 반환되고 원인은 errno에 있다
        exit(1);
    } else if (rc == 0) {
        x = 200; // 자식은 부모 주소 공간의 복사본을 갖는다. 부모의 x는 그대로다
        printf("child: pid=%d ppid=%d x=%d\n", (int)getpid(), (int)getppid(), x);
        exit(42);
    }

    int status = 0;
    pid_t done = wait(&status); // 자식이 끝날 때까지 block. 끝난 자식의 pid를 돌려준다
    if (done < 0) {
        perror("wait");
        exit(1);
    }
    if (WIFEXITED(status)) {
        printf("parent: child %d exited with code %d (child pid from fork=%d) x=%d\n",
               (int)done, WEXITSTATUS(status), (int)rc, x);
    }
    return 0;
}
