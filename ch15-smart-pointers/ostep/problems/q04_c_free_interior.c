// 문제 q04 — 유형: C 대응 | 난이도: ★★☆ | OSTEP 17.2 Tracking The Size Of Allocated Regions (header, magic)
// 질문:
//   1) 이 프로그램은 어디서 어떻게 끝날까? 마지막 printf 는 찍힐까?
//   2) OSTEP 의 header 방식 할당기라면 free(p + 8) 은 header 로 어느 바이트를 읽게 되나?
//   3) Rust 의 Box<T> 로는 왜 같은 실수를 (safe 코드로) 할 수 없나?
// 컴파일: cc -Wall -o <scratchpad>/q04 q04_c_free_interior.c && <scratchpad>/q04; echo "exit=$?"
// 주의: 할당되지 않은 포인터를 free 하는 것은 UB 다. 결과는 libc 구현에 따라 다르다.

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    char *p = malloc(32);
    if (p == NULL) {
        perror("malloc");
        return 1;
    }
    strcpy(p, "AAAAAAAABBBBBBBB");

    char *q = p + 8; // 같은 블록 안쪽을 가리키는 포인터
    printf("p = %p, q = %p, *q = %s\n", (void *)p, (void *)q, q);

    free(q); // 원래는 free(p) 여야 한다
    printf("after free(q)\n");
    return 0;
}
