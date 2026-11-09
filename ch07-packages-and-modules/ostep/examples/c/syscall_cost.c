/*
 * syscall_cost.c — OSTEP 6장 Homework (Measurement): 타이머 정밀도와 system call 비용 측정.
 *
 * 관련: OSTEP 6.2 (trap / return-from-trap), ASIDE "How long context switches take", Homework
 *
 * 컴파일·실행:
 *   cc -Wall -O2 -o /tmp/syscall_cost syscall_cost.c && /tmp/syscall_cost
 *
 * 주의: 결과는 CPU, OS 버전, 전원 상태, 다른 부하에 따라 크게 달라진다. 여러 번 돌려 최솟값·중앙값을 보라.
 */
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>

#define N 1000000

static double now_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return ts.tv_sec * 1e9 + ts.tv_nsec;
}

int main(void) {
    /* 1) gettimeofday 정밀도: 연속 호출에서 값이 바뀌는 최소 간격 */
    struct timeval a, b;
    long min_step = 1000000;
    for (int i = 0; i < 1000; i++) {
        gettimeofday(&a, NULL);
        do {
            gettimeofday(&b, NULL);
        } while (b.tv_sec == a.tv_sec && b.tv_usec == a.tv_usec);
        long step = (b.tv_sec - a.tv_sec) * 1000000L + (b.tv_usec - a.tv_usec);
        if (step < min_step)
            min_step = step;
    }
    printf("gettimeofday 최소 증가폭      : %ld us\n", min_step);

    /* 2) clock_gettime 연속 호출 간격 (호출 자체 비용 + 해상도) */
    double t0 = now_ns();
    for (int i = 0; i < N; i++)
        (void)now_ns();
    double t1 = now_ns();
    printf("clock_gettime 1회             : %.1f ns\n", (t1 - t0) / N);

    /* 3) 0바이트 read: 실제로 커널에 들어갔다 나오는 system call */
    int fd = open("/dev/null", O_RDONLY);
    if (fd < 0) {
        perror("open /dev/null");
        return 1;
    }
    char buf[1];
    t0 = now_ns();
    for (int i = 0; i < N; i++) {
        if (read(fd, buf, 0) < 0) {
            perror("read");
            return 1;
        }
    }
    t1 = now_ns();
    printf("read(fd, buf, 0) 1회          : %.1f ns\n", (t1 - t0) / N);

    /* 4) getppid: 인자 없는 가벼운 system call */
    t0 = now_ns();
    for (int i = 0; i < N; i++)
        (void)getppid();
    t1 = now_ns();
    printf("getppid() 1회                 : %.1f ns\n", (t1 - t0) / N);

    /* 5) 비교용: 커널에 들어가지 않는 user mode 연산 (volatile 덧셈) */
    volatile int sink = 0;
    t0 = now_ns();
    for (int i = 0; i < N; i++)
        sink += i;
    t1 = now_ns();
    printf("user mode 덧셈 1회 (비교)     : %.2f ns\n", (t1 - t0) / N);

    close(fd);
    return 0;
}
