// 문제 q01 — 유형: C 대응 | 난이도: ★★☆ | OSTEP 27.2 Thread Completion
// 질문: (1) 아래 C 코드의 버그는 무엇인가? clang은 경고를 줄까?
//       (2) 실행하면 무엇이 출력될까? 항상 같을까?
//       (3) Rust에서 같은 의도(스레드가 계산한 값을 돌려받기)를 쓰면 어떻게 되나?
//           특히 스레드 안 지역 변수의 참조자 &T를 돌려주려 하면?
//
// 컴파일: cc -Wall -o q01 q01_return_stack_pointer.c -lpthread
#include <pthread.h>
#include <stdio.h>

typedef struct {
    int a;
    int b;
} myret_t;

void *mythread(void *arg) {
    (void)arg;
    myret_t r;  // 스레드의 스택에 있다
    r.a = 1;
    r.b = 2;
    return (void *)&r;
}

int main(void) {
    pthread_t p;
    myret_t *m;
    pthread_create(&p, NULL, mythread, NULL);
    pthread_join(p, (void **)&m);
    printf("returned %d %d\n", m->a, m->b);
    return 0;
}
