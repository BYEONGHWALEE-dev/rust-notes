// OSTEP 32.3 Deadlock Bugs — Why Do Deadlocks Occur? / Prevention: Circular Wait — 자체 작성 예제
// 스레드 1은 L1 → L2, 스레드 2는 L2 → L1 순서로 잡는다(그림 32.2의 cycle).
//   bad     : 서로 반대 순서 → 둘 다 첫 락을 잡은 뒤 상대 락을 기다리며 영원히 멈춘다(deadlock).
//             usleep으로 "첫 락을 잡은 직후 문맥 전환"을 흉내 내서 거의 매번 재현된다.
//   ordered : 두 스레드 모두 주소가 작은 락부터 잡는다(total lock ordering) → cycle이 없어 끝난다.
//
// 컴파일: cc -Wall -o lock_order_deadlock lock_order_deadlock.c -lpthread
// 실행:   ./lock_order_deadlock ordered
//         ./lock_order_deadlock bad      (멈추면 Ctrl-C)
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

static pthread_mutex_t L1 = PTHREAD_MUTEX_INITIALIZER;
static pthread_mutex_t L2 = PTHREAD_MUTEX_INITIALIZER;
static int ordered;

static void lock_two(pthread_mutex_t *a, pthread_mutex_t *b) {
    if (ordered && a > b) {  // 주소 순서로 정렬: 누가 호출하든 같은 순서가 된다
        pthread_mutex_t *t = a;
        a = b;
        b = t;
    }
    pthread_mutex_lock(a);
    usleep(1000);
    pthread_mutex_lock(b);
}

static void *t1(void *arg) {
    (void)arg;
    lock_two(&L1, &L2);
    printf("T1 got both\n");
    pthread_mutex_unlock(&L2);
    pthread_mutex_unlock(&L1);
    return NULL;
}

static void *t2(void *arg) {
    (void)arg;
    lock_two(&L2, &L1);
    printf("T2 got both\n");
    pthread_mutex_unlock(&L1);
    pthread_mutex_unlock(&L2);
    return NULL;
}

int main(int argc, char *argv[]) {
    if (argc != 2) {
        fprintf(stderr, "usage: %s <bad|ordered>\n", argv[0]);
        return 1;
    }
    ordered = strcmp(argv[1], "ordered") == 0;
    setvbuf(stdout, NULL, _IONBF, 0);
    pthread_t a, b;
    pthread_create(&a, NULL, t1, NULL);
    pthread_create(&b, NULL, t2, NULL);
    pthread_join(a, NULL);
    pthread_join(b, NULL);
    printf("done\n");
    return 0;
}
