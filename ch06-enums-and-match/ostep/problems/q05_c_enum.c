/* 문제 q05 — 유형: C 대응 | 난이도: ★★☆ | OSTEP 4.5 그림 4.5 enum proc_state
 * 질문: (1) cc -Wall로 컴파일하면 경고가 몇 개, 무엇에 대해 나올까?
 *       (2) 실행 출력 3줄은?
 *       (3) 같은 코드를 Rust enum + match로 쓰면 어느 줄이 어떤 에러가 되나? (두 군데)
 * 컴파일: cc -Wall -o /tmp/q05 q05_c_enum.c && /tmp/q05
 */
#include <stdio.h>

enum proc_state { UNUSED, EMBRYO, SLEEPING, RUNNABLE, RUNNING, ZOMBIE };

static const char *name(enum proc_state s) {
    switch (s) {
    case UNUSED:   return "UNUSED";
    case EMBRYO:   return "EMBRYO";
    case SLEEPING: return "SLEEPING";
    case RUNNABLE: return "RUNNABLE";
    case RUNNING:  return "RUNNING";
    }
    return "???";
}

int main(void) {
    enum proc_state s = RUNNING;
    printf("%s\n", name(s));
    s = 42;
    printf("%s\n", name(s));
    s = ZOMBIE;
    printf("%s\n", name(s));
    return 0;
}
