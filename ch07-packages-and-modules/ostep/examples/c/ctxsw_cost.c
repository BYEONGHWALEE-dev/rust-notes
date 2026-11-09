/*
 * ctxsw_cost.c — OSTEP 6장 Homework (Measurement): 파이프 두 개로 두 프로세스가 핑퐁하며 context switch 비용 추정.
 *
 * 관련: OSTEP 6.3 (context switch), Homework의 lmbench 방식
 *
 * 컴파일·실행:
 *   cc -Wall -O2 -o /tmp/ctxsw_cost ctxsw_cost.c && /tmp/ctxsw_cost
 *
 * 방법: 부모가 pipe1에 1바이트 write → pipe2에서 read(블록) → 자식이 pipe1에서 read → pipe2에 write → …
 *       왕복 1회 = 최소 context switch 2회 + system call 4회(write 2, read 2).
 *
 * 주의: OSTEP은 두 프로세스를 같은 CPU에 묶으라고 한다(Linux sched_setaffinity).
 *       macOS에는 프로세스를 특정 코어에 고정하는 API가 없어서, 두 프로세스가 다른 코어에서 돌면
 *       "switch 비용"이 아니라 "코어 간 깨우기 지연"을 재게 된다. 결과는 환경 의존이다.
 *       Linux(bh_dev)에서는 `taskset -c 0 /tmp/ctxsw_cost`로 한 코어에 묶어 비교해 보라.
 */
#include <stdio.h>
#include <stdlib.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

#define ROUNDS 100000

static double now_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return ts.tv_sec * 1e9 + ts.tv_nsec;
}

int main(void) {
    int p1[2], p2[2];
    if (pipe(p1) < 0 || pipe(p2) < 0) {
        perror("pipe");
        return 1;
    }
    char c = 'x';
    pid_t pid = fork();
    if (pid < 0) {
        perror("fork");
        return 1;
    }
    if (pid == 0) {
        for (int i = 0; i < ROUNDS; i++) {
            if (read(p1[0], &c, 1) != 1 || write(p2[1], &c, 1) != 1) {
                perror("child pipe");
                _exit(1);
            }
        }
        _exit(0);
    }
    double t0 = now_ns();
    for (int i = 0; i < ROUNDS; i++) {
        if (write(p1[1], &c, 1) != 1 || read(p2[0], &c, 1) != 1) {
            perror("parent pipe");
            return 1;
        }
    }
    double t1 = now_ns();
    int status;
    waitpid(pid, &status, 0);
    double rt = (t1 - t0) / ROUNDS;
    printf("왕복 %d회, 왕복 1회 평균         : %.0f ns\n", ROUNDS, rt);
    printf("context switch 1회 추정 (왕복/2): %.0f ns (system call 4회 비용 포함)\n", rt / 2);
    return 0;
}
