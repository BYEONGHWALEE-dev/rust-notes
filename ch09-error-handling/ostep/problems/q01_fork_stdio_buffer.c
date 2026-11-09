// 문제 q01 — 유형: 출력 예측 | 난이도: ★★☆ | OSTEP 5.1 The fork() System Call
// 질문: 이 프로그램은 무엇을 출력할까? "A"는 몇 번 찍히나? 이유는?
//   힌트: printf는 바로 write(2)를 부르지 않고 사용자 공간 버퍼(stdio buffer)에 모은다.
//   (보너스) fork 바로 앞에 fflush(stdout);을 넣으면 출력이 어떻게 바뀌나?
// 확인: cc -Wall -o /tmp/q01 q01_fork_stdio_buffer.c && /tmp/q01
#include <stdio.h>
#include <sys/wait.h>
#include <unistd.h>

int main(void) {
    printf("A");
    pid_t rc = fork();
    if (rc == 0) {
        printf("B\n");
        return 0;
    }
    wait(NULL);
    printf("C\n");
    return 0;
}
