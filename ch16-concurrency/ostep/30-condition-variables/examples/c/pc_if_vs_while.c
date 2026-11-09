// OSTEP 30.2 The Producer/Consumer (Bounded Buffer) Problem (그림 30.6, 30.10) — 자체 작성 예제
// 칸 1개짜리 버퍼, producer 1개, consumer 2개.
//   if     : CV 1개 + if로 한 번만 검사 (그림 30.6 방식). Mesa semantics에서는 깨어난 뒤
//            다른 consumer가 먼저 값을 가져갈 수 있어 "빈 버퍼에서 get"이 일어난다.
//   while2 : CV 2개(empty/fill) + while로 재검사 (그림 30.10 방식). 항상 올바르다.
// 빈 버퍼에서 get하면 즉시 메시지를 찍고 종료한다(그림의 assert(count == 1)에 해당).
//
// 컴파일: cc -Wall -O0 -o pc pc_if_vs_while.c -lpthread
// 실행:   ./pc 1000000 if
//         ./pc 1000000 while2
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int buffer;
static int count = 0;  // 0=비었음, 1=찼음
static long loops;
static int use_if;

static pthread_mutex_t m = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t cv = PTHREAD_COND_INITIALIZER;     // if 모드에서 쓰는 단일 CV
static pthread_cond_t empty = PTHREAD_COND_INITIALIZER;  // while2: producer가 기다림
static pthread_cond_t fill = PTHREAD_COND_INITIALIZER;   // while2: consumer가 기다림

static long gets_done = 0;

static void put(int v) {
    if (count != 0) {
        printf("BUG: full buffer에 put (gets_done=%ld)\n", gets_done);
        exit(1);
    }
    buffer = v;
    count = 1;
}

static int get(void) {
    if (count != 1) {
        printf("BUG: empty buffer에서 get (gets_done=%ld)\n", gets_done);
        exit(1);
    }
    count = 0;
    gets_done++;
    return buffer;
}

static void *producer(void *arg) {
    (void)arg;
    for (long i = 0; i < loops + 2; i++) {  // 마지막 2개는 consumer 종료용 -1
        int v = i < loops ? (int)i : -1;
        pthread_mutex_lock(&m);
        if (use_if) {
            if (count == 1) pthread_cond_wait(&cv, &m);
            put(v);
            pthread_cond_signal(&cv);
        } else {
            while (count == 1) pthread_cond_wait(&empty, &m);
            put(v);
            pthread_cond_signal(&fill);
        }
        pthread_mutex_unlock(&m);
    }
    return NULL;
}

static void *consumer(void *arg) {
    long *mine = arg;
    for (;;) {
        pthread_mutex_lock(&m);
        int v;
        if (use_if) {
            if (count == 0) pthread_cond_wait(&cv, &m);
            v = get();
            pthread_cond_signal(&cv);
        } else {
            while (count == 0) pthread_cond_wait(&fill, &m);
            v = get();
            pthread_cond_signal(&empty);
        }
        pthread_mutex_unlock(&m);
        if (v == -1) break;
        (*mine)++;
    }
    return NULL;
}

int main(int argc, char *argv[]) {
    if (argc != 3) {
        fprintf(stderr, "usage: %s <loops> <if|while2>\n", argv[0]);
        return 1;
    }
    loops = atol(argv[1]);
    use_if = strcmp(argv[2], "if") == 0;

    long c1 = 0, c2 = 0;
    pthread_t p, t1, t2;
    pthread_create(&p, NULL, producer, NULL);
    pthread_create(&t1, NULL, consumer, &c1);
    pthread_create(&t2, NULL, consumer, &c2);
    pthread_join(p, NULL);
    pthread_join(t1, NULL);
    pthread_join(t2, NULL);
    printf("mode=%s consumed=%ld (expected %ld)\n", argv[2], c1 + c2, loops);
    return 0;
}
