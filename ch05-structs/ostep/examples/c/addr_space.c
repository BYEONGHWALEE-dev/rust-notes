/*
 * addr_space.c — 실행 중인 프로세스의 주소 공간(address space) 구성 요소를 직접 찍어 본다.
 *
 * 관련: OSTEP 4.1 (machine state: memory = address space, registers, PC/SP),
 *       4.3 / 그림 4.1 (code, static data, heap, stack을 주소 공간에 올리는 과정)
 *
 * 컴파일·실행:
 *   cc -Wall -o /tmp/addr_space addr_space.c && /tmp/addr_space a b c
 *
 * 주의: 실제 주소 값은 ASLR(주소 공간 배치 무작위화) 때문에 실행마다 달라진다.
 *       순서(code < data < heap < ... < stack)도 OS·아키텍처마다 다를 수 있다.
 */
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>
#include <fcntl.h>

int initialized_global = 42; /* static data (.data) */
int zeroed_global;           /* static data (.bss) */

int main(int argc, char *argv[]) {
    int local = 7;                     /* stack */
    int *heap = malloc(sizeof(int));   /* heap */
    *heap = 99;

    printf("pid                 : %d (부모 %d)\n", getpid(), getppid());
    printf("code   &main        : %p\n", (void *)main);
    printf("data   &initialized : %p\n", (void *)&initialized_global);
    printf("bss    &zeroed      : %p (값 %d, OS가 0으로 채워 줌)\n", (void *)&zeroed_global, zeroed_global);
    printf("heap   malloc()     : %p\n", (void *)heap);
    printf("stack  &local       : %p\n", (void *)&local);
    printf("stack  &argc        : %p (main 매개변수. 값은 OS가 준 argc=%d)\n", (void *)&argc, argc);
    for (int i = 0; i < argc; i++)
        printf("       argv[%d]      : %p \"%s\"\n", i, (void *)argv[i], argv[i]);

    /* 4.3: UNIX 프로세스는 기본으로 fd 0, 1, 2가 열려 있다 */
    for (int fd = 0; fd < 4; fd++)
        printf("fd %d                : %s\n", fd, fcntl(fd, F_GETFD) != -1 ? "열림" : "닫힘");

    free(heap);
    return 0;
}
