/*
 * mem_bugs.c — OSTEP 14.4 Common Errors 일곱 가지를 모드별로 하나씩 일으킨다.
 *
 * 관련: OSTEP 14.4 (Forgetting To Allocate / Not Allocating Enough / Forgetting to
 *       Initialize / Forgetting To Free / Freeing Before Done(dangling) /
 *       Freeing Repeatedly(double free) / Calling free() Incorrectly)
 *
 * 컴파일:
 *   cc -Wall -g -o /tmp/mem_bugs mem_bugs.c                          # 그냥 실행
 *   cc -Wall -g -fsanitize=address -o /tmp/mem_bugs_asan mem_bugs.c  # AddressSanitizer
 * 실행:
 *   /tmp/mem_bugs <mode>      mode = noalloc | small | uninit | leak | dangling | double | badfree
 *   leaks --atExit -- /tmp/mem_bugs leak    # macOS에서 leak 확인 (valgrind 대신)
 *
 * 주의: 모든 모드가 정의되지 않은 동작(UB)이다. 그냥 실행했을 때의 결과는
 *       allocator 구현·OS·컴파일 옵션에 따라 달라지는 비결정적 결과다.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void forget_to_allocate(void) {
    const char *src = "hello";
    char *dst = NULL; /* 할당 안 함. 원문 예시는 초기화도 안 한 포인터지만 결과를 재현하려고 NULL로 둔다 */
    strcpy(dst, src);
    printf("dst=%s\n", dst);
}

static void not_enough(void) {
    const char *src = "hello";
    char *dst = malloc(strlen(src)); /* +1(NUL) 빠짐: 1바이트 overflow */
    strcpy(dst, src);
    printf("dst=%s (운 좋으면 멀쩡해 보인다)\n", dst);
    free(dst);
}

static void forget_to_init(void) {
    int *a = malloc(4 * sizeof(int)); /* calloc이 아니므로 내용은 미정 */
    int sum = 0;
    for (int i = 0; i < 4; i++)
        sum += a[i];
    printf("sum of uninitialized = %d\n", sum);
    free(a);
}

static void forget_to_free(void) {
    for (int i = 0; i < 3; i++) {
        char *p = malloc(100);
        snprintf(p, 100, "leak #%d", i);
        printf("%s\n", p);
        /* free(p) 없음: 루프마다 100바이트씩 잃는다 */
    }
}

static void dangling(void) {
    int *p = malloc(sizeof(int));
    *p = 42;
    free(p);
    int *q = malloc(sizeof(int)); /* 방금 해제한 칸을 재사용할 수 있다 */
    *q = 7;
    printf("*p after free = %d (q=%p, p=%p)\n", *p, (void *)q, (void *)p);
    free(q);
}

static void double_free(void) {
    char *p = malloc(16);
    free(p);
    free(p);
    printf("double free 이후에도 살아 있음\n");
}

static void bad_free(void) {
    int *data = malloc(100 * sizeof(int));
    free(data + 50); /* malloc이 돌려준 주소가 아님 */
    printf("bad free 이후에도 살아 있음\n");
}

int main(int argc, char *argv[]) {
    if (argc != 2) {
        fprintf(stderr, "usage: %s noalloc|small|uninit|leak|dangling|double|badfree\n", argv[0]);
        return 2;
    }
    const char *m = argv[1];
    if (!strcmp(m, "noalloc")) forget_to_allocate();
    else if (!strcmp(m, "small")) not_enough();
    else if (!strcmp(m, "uninit")) forget_to_init();
    else if (!strcmp(m, "leak")) forget_to_free();
    else if (!strcmp(m, "dangling")) dangling();
    else if (!strcmp(m, "double")) double_free();
    else if (!strcmp(m, "badfree")) bad_free();
    else {
        fprintf(stderr, "unknown mode: %s\n", m);
        return 2;
    }
    return 0;
}
