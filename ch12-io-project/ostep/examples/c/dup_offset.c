// OSTEP 39.4 Reading and Writing Files (file descriptor와 open file table), 5장 Homework 질문 2와 연결
// 같은 파일을 open 두 번 → open file table 항목 2개 → offset이 따로 움직인다.
// dup(또는 fork) → 같은 항목을 가리키는 fd 2개 → offset을 공유한다.
// 컴파일·실행: cc -Wall -o /tmp/dup_offset dup_offset.c && (cd /tmp && ./dup_offset)
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>

static void read2(const char *label, int fd) {
    char buf[3] = {0};
    ssize_t n = read(fd, buf, 2);
    if (n < 0) { perror("read"); exit(1); }
    printf("%-8s fd=%d read \"%s\" -> offset now %lld\n", label, fd, buf, (long long)lseek(fd, 0, SEEK_CUR));
}

int main(void) {
    int w = open("dup_demo.txt", O_CREAT | O_WRONLY | O_TRUNC, 0644);
    if (w < 0 || write(w, "abcdef", 6) != 6) { perror("setup"); return 1; }
    close(w);

    int a = open("dup_demo.txt", O_RDONLY);
    int b = open("dup_demo.txt", O_RDONLY);
    read2("open#1", a);
    read2("open#2", b); // 따로 열었으니 처음부터 "ab"
    int c = dup(a);
    read2("dup(a)", c); // a의 offset(2)을 공유하므로 "cd"
    read2("open#1", a); // c가 옮긴 offset(4)에서 "ef"
    close(a);
    close(b);
    close(c);
    unlink("dup_demo.txt");
    return 0;
}
