// OSTEP 26.2 Why It Gets Worse: Shared Data (그림 26.6 계열) — 자체 작성 예제
// 스레드 2개가 공유 카운터를 N번씩 증가시킨다. mode에 따라 보호 방법을 바꾼다.
//   none   : 보호 없음 → data race. 결과가 2N보다 작게, 실행마다 다르게 나온다(C 표준상 UB).
//   mutex  : pthread_mutex로 critical section 보호 → 항상 2N
//   atomic : C11 atomic_fetch_add → 항상 2N
//
// 컴파일: cc -Wall -O0 -o race_counter race_counter.c -lpthread
// 실행:   ./race_counter 1000000 none
//         ./race_counter 1000000 mutex
//         ./race_counter 1000000 atomic
// TSan:   cc -g -fsanitize=thread -o race_tsan race_counter.c && ./race_tsan 1000 none
#include <pthread.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static volatile long counter = 0;  // volatile: 최적화로 루프가 한 번의 덧셈으로 접히는 것을 막아 race를 잘 보이게 한다
static atomic_long acounter = 0;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
static long loops;
static const char *mode;

static void *worker(void *arg) {
    (void)arg;
    for (long i = 0; i < loops; i++) {
        if (strcmp(mode, "mutex") == 0) {
            pthread_mutex_lock(&lock);
            counter++;
            pthread_mutex_unlock(&lock);
        } else if (strcmp(mode, "atomic") == 0) {
            atomic_fetch_add(&acounter, 1);
        } else {
            counter++;  // load → add → store 세 단계. 중간에 다른 스레드가 끼어들 수 있다
        }
    }
    return NULL;
}

int main(int argc, char *argv[]) {
    if (argc != 3) {
        fprintf(stderr, "usage: %s <loops> <none|mutex|atomic>\n", argv[0]);
        return 1;
    }
    loops = atol(argv[1]);
    mode = argv[2];

    pthread_t p1, p2;
    pthread_create(&p1, NULL, worker, NULL);
    pthread_create(&p2, NULL, worker, NULL);
    pthread_join(p1, NULL);
    pthread_join(p2, NULL);

    long result = strcmp(mode, "atomic") == 0 ? atomic_load(&acounter) : counter;
    printf("mode=%s expected=%ld actual=%ld\n", mode, 2 * loops, result);
    return 0;
}
