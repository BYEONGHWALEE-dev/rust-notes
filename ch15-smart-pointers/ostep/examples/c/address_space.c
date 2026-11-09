// address_space.c — OSTEP 13.4 ASIDE "Every Address You See Is Virtual" 와 같은 개념의 자체 예제
// code / 전역(data) / heap / stack 의 가상 주소를 찍어서 주소 공간 배치를 본다.
// heap 블록 두 개, stack 변수 두 개(바깥 함수와 안쪽 함수)를 찍어 성장 방향도 본다.
//
// 컴파일: cc -Wall -o <scratchpad>/address_space address_space.c && <scratchpad>/address_space
// 주의: ASLR 때문에 실행마다 주소가 다르다. 순서·간격만 보라.

#include <stdio.h>
#include <stdlib.h>

static int global_counter = 1;

static void inner(int *outer_local) {
    int inner_local = 2;
    printf("stack (outer)   : %p\n", (void *)outer_local);
    printf("stack (inner)   : %p  (%s)\n", (void *)&inner_local,
           (char *)&inner_local < (char *)outer_local ? "lower: stack grows down"
                                                      : "higher");
}

int main(void) {
    int *h1 = malloc(16);
    int *h2 = malloc(16);
    if (h1 == NULL || h2 == NULL) {
        perror("malloc");
        return 1;
    }
    int outer_local = 1;

    printf("code  (main)    : %p\n", (void *)main);
    printf("data  (global)  : %p\n", (void *)&global_counter);
    printf("heap  (1st)     : %p\n", (void *)h1);
    printf("heap  (2nd)     : %p\n", (void *)h2);
    inner(&outer_local);

    free(h2);
    free(h1);
    return 0;
}
