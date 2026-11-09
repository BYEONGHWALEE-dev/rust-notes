// protection.c — OSTEP 16.2 ASIDE "The Segmentation Fault", 16.4 Support for Sharing(protection bits)
// 읽기 전용(r-x, r--) 영역에 쓰거나, 매핑되지 않은 주소를 읽으면 하드웨어가 trap 하고
// OS 가 프로세스에 signal 을 보낸다. 자식 프로세스에서 하나씩 해 보고 부모가 어떤 signal 로 죽었는지 출력한다.
//
// 컴파일: cc -Wall -o <scratchpad>/protection protection.c && <scratchpad>/protection
// 주의: 세 경우 모두 C 표준으로는 UB 다. 어떤 signal 이 오는지는 OS·CPU 에 따라 다르다
//       (macOS arm64 에서는 SIGBUS 가 나오기도 한다). 오늘날 하드웨어는 segment 가 아니라
//       page 단위 보호 비트로 이 검사를 한다(ch19 ostep 의 PTE R/W/X 비트).

#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

static void write_string_literal(void) {
    char *s = "hello"; // 문자열 리터럴은 읽기 전용 영역에 있다
    s[0] = 'H';
}

static void write_code(void) {
    volatile unsigned char *code = (volatile unsigned char *)write_string_literal;
    code[0] = 0; // code 영역은 r-x
}

static void read_null(void) {
    volatile int *p = NULL; // 주소 0 근처는 매핑되지 않는다
    printf("%d\n", *p);
}

static void run(const char *label, void (*fn)(void)) {
    fflush(stdout);
    pid_t pid = fork();
    if (pid < 0) {
        perror("fork");
        exit(1);
    }
    if (pid == 0) {
        fn();
        printf("%-22s: no fault (unexpected)\n", label);
        exit(0);
    }
    int status;
    if (waitpid(pid, &status, 0) < 0) {
        perror("waitpid");
        exit(1);
    }
    if (WIFSIGNALED(status))
        printf("%-22s: killed by signal %d (%s)\n", label, WTERMSIG(status),
               strsignal(WTERMSIG(status)));
    else
        printf("%-22s: exited with %d\n", label, WEXITSTATUS(status));
}

int main(void) {
    run("write string literal", write_string_literal);
    run("write code", write_code);
    run("read NULL", read_null);
    return 0;
}
