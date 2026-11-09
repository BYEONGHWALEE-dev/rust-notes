// OSTEP 27.1~27.4 Thread Creation / Completion / Locks / Condition Variables — 자체 작성 예제
// pthread API 네 가지를 한 파일에서 쓴다.
//   1) pthread_create에 struct 포인터로 인자 넘기기
//   2) pthread_join으로 반환값 받기 (heap에 할당해서 돌려준다: 스택 주소를 돌려주면 안 된다)
//   3) pthread_mutex로 공유 합계 보호
//   4) pthread_cond로 "준비됐다" 신호 기다리기 (while로 재확인)
//
// 컴파일: cc -Wall -o thread_api thread_api.c -lpthread
// 실행:   ./thread_api
#include <assert.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    int id;
    int n;  // 1..=n 을 더한다
} arg_t;

typedef struct {
    int id;
    long sum;
} ret_t;

static long total = 0;
static pthread_mutex_t total_lock = PTHREAD_MUTEX_INITIALIZER;

static int ready = 0;
static pthread_mutex_t ready_lock = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t ready_cond = PTHREAD_COND_INITIALIZER;

static void *worker(void *p) {
    arg_t *a = p;

    // 4) main이 ready=1로 바꿀 때까지 잠든다. wait는 락을 풀고 잠들었다가 깨면 다시 잡는다.
    pthread_mutex_lock(&ready_lock);
    while (ready == 0)
        pthread_cond_wait(&ready_cond, &ready_lock);
    pthread_mutex_unlock(&ready_lock);

    long s = 0;
    for (int i = 1; i <= a->n; i++) s += i;

    // 3) 공유 합계는 락으로 보호
    pthread_mutex_lock(&total_lock);
    total += s;
    pthread_mutex_unlock(&total_lock);

    // 2) 반환값은 heap에. 스택 변수 주소를 돌려주면 스레드가 끝난 뒤 dangling pointer가 된다
    ret_t *r = malloc(sizeof(*r));
    assert(r != NULL);
    r->id = a->id;
    r->sum = s;
    return r;
}

int main(void) {
    pthread_t th[3];
    arg_t args[3] = {{0, 10}, {1, 100}, {2, 1000}};

    for (int i = 0; i < 3; i++) {
        int rc = pthread_create(&th[i], NULL, worker, &args[i]);  // 1) 인자는 void*로
        assert(rc == 0);
    }

    pthread_mutex_lock(&ready_lock);
    ready = 1;
    pthread_cond_broadcast(&ready_cond);  // 기다리는 스레드가 여럿이라 broadcast
    pthread_mutex_unlock(&ready_lock);

    for (int i = 0; i < 3; i++) {
        ret_t *r;
        pthread_join(th[i], (void **)&r);  // join 순서가 출력 순서를 정한다
        printf("thread %d: sum=%ld\n", r->id, r->sum);
        free(r);
    }
    printf("total=%ld\n", total);
    return 0;
}
