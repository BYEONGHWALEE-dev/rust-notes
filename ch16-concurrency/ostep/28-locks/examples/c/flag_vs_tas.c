// OSTEP 28.6 First Attempt: A Simple Flag (그림 28.1) / 28.7 Test And Set (그림 28.3) — 자체 작성 예제
// 같은 카운터를 세 가지 "락"으로 보호해 본다.
//   flag : 일반 변수 flag를 "검사 → 설정" 두 단계로 잡는 락. 검사와 설정 사이에 끼어들 수 있어 상호 배제가 깨진다.
//   tas  : C11 atomic_flag_test_and_set(= 하드웨어 atomic exchange)으로 만든 spin lock. 상호 배제가 지켜진다.
//   ticket: atomic_fetch_add로 만든 ticket lock(28.11). 도착 순서대로 잡으므로 starvation이 없다.
//
// 컴파일: cc -Wall -O0 -o flag_vs_tas flag_vs_tas.c -lpthread
// 실행:   ./flag_vs_tas 4 200000 flag
//         ./flag_vs_tas 4 200000 tas
//         ./flag_vs_tas 4 200000 ticket
#include <pthread.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static volatile long counter = 0;
static long loops;
static int kind;  // 0=flag, 1=tas, 2=ticket

// --- 그림 28.1 방식: 틀린 락 ---
static volatile int flag = 0;
static void flag_lock(void) {
    while (flag == 1)
        ;          // spin
    flag = 1;      // 검사와 설정 사이에 다른 스레드가 같은 0을 보고 들어올 수 있다
}
static void flag_unlock(void) { flag = 0; }

// --- test-and-set spin lock ---
static atomic_flag tas = ATOMIC_FLAG_INIT;
static void tas_lock(void) {
    while (atomic_flag_test_and_set_explicit(&tas, memory_order_acquire))
        ;  // 이전 값이 true(누가 잡고 있음)면 계속 돈다
}
static void tas_unlock(void) { atomic_flag_clear_explicit(&tas, memory_order_release); }

// --- ticket lock ---
static atomic_ulong next_ticket = 0;
static atomic_ulong now_serving = 0;
static void ticket_lock(void) {
    unsigned long my = atomic_fetch_add(&next_ticket, 1);
    while (atomic_load_explicit(&now_serving, memory_order_acquire) != my)
        ;
}
static void ticket_unlock(void) { atomic_fetch_add_explicit(&now_serving, 1, memory_order_release); }

static void *worker(void *arg) {
    (void)arg;
    for (long i = 0; i < loops; i++) {
        if (kind == 0) flag_lock(); else if (kind == 1) tas_lock(); else ticket_lock();
        counter++;
        if (kind == 0) flag_unlock(); else if (kind == 1) tas_unlock(); else ticket_unlock();
    }
    return NULL;
}

int main(int argc, char *argv[]) {
    if (argc != 4) {
        fprintf(stderr, "usage: %s <threads> <loops> <flag|tas|ticket>\n", argv[0]);
        return 1;
    }
    int n = atoi(argv[1]);
    loops = atol(argv[2]);
    kind = strcmp(argv[3], "flag") == 0 ? 0 : strcmp(argv[3], "tas") == 0 ? 1 : 2;

    pthread_t th[64];
    if (n < 1 || n > 64) return 1;
    for (int i = 0; i < n; i++) pthread_create(&th[i], NULL, worker, NULL);
    for (int i = 0; i < n; i++) pthread_join(th[i], NULL);
    printf("lock=%s expected=%ld actual=%ld\n", argv[3], n * loops, counter);
    return 0;
}
