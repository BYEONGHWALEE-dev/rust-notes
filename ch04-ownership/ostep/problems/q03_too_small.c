/* 문제 q03 — 유형: 출력 예측(C 대응) | 난이도: ★★☆ | OSTEP 14.4 Not Allocating Enough Memory
 * 질문: (1) 그냥 컴파일해 실행하면 무엇이 출력될까? 프로그램이 죽을까?
 *       (2) -fsanitize=address로 컴파일해 실행하면 어떤 에러가, 몇 바이트짜리 영역에 대해 보고될까?
 *       (3) Rust에서 String으로 같은 복사를 하면 왜 이 버그가 생기지 않나?
 * 컴파일: cc -Wall -o /tmp/q03 q03_too_small.c && /tmp/q03
 *         cc -Wall -g -fsanitize=address -o /tmp/q03a q03_too_small.c && /tmp/q03a
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(void) {
    const char *src = "ostep";
    char *dst = malloc(strlen(src));
    strcpy(dst, src);
    printf("copied: %s (len %zu)\n", dst, strlen(dst));
    free(dst);
    return 0;
}
