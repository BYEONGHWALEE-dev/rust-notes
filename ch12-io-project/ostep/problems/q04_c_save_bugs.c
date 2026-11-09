// 문제 q04 — 유형: C 대응 | 난이도: ★★☆ | OSTEP 39.3–39.7 (open, write, close, fsync, rename)
// 질문: save()에는 버그가 세 개 있다.
//   (1) 세 버그를 찾아라. (main의 출력 "next fd"가 힌트 하나)
//   (2) Rust의 File / write_all / Drop은 그중 어떤 버그를 막아 주나? 막아 주지 못하는 것은?
//   (3) 막지 못하는 버그는 어떻게 고치나?
// 확인: cc -Wall -o /tmp/q04 q04_c_save_bugs.c && (cd /tmp && ./q04)
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

int save(const char *path, const char *data) {
    int fd = open(path, O_WRONLY | O_CREAT | O_TRUNC, 0644);
    if (fd < 0)
        return -1;
    if (strlen(data) == 0)
        return 0;
    write(fd, data, strlen(data));
    return close(fd);
}

int main(void) {
    save("q04.txt", "");
    save("q04.txt", "");
    save("q04.txt", "");
    int fd = open("q04.txt", O_RDONLY);
    printf("next fd = %d\n", fd);
    close(fd);
    unlink("q04.txt");
    return 0;
}
