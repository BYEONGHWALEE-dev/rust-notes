// 문제 q01 — 유형: 출력 예측 | 난이도: ★★☆ | OSTEP 39.4 Reading and Writing Files, 39.5 lseek()
// 질문: 이 프로그램이 출력하는 네 줄(A~D)을 예측하라.
//   - A: write 직후 read하면 무엇을 읽나? (offset은 어디에 있나)
//   - D: 파일 끝을 넘어 lseek한 뒤 쓰면 파일 크기는? 그 사이 바이트는 무엇인가?
//   (보너스) Rust의 File로 같은 일을 하는 코드를 써 보라 (Seek, SeekFrom::End(-3)).
// 확인: cc -Wall -o /tmp/q01 q01_lseek_predict.c && (cd /tmp && ./q01)
#include <fcntl.h>
#include <stdio.h>
#include <sys/stat.h>
#include <unistd.h>

int main(void) {
    int fd = open("q01.txt", O_CREAT | O_RDWR | O_TRUNC, 0644);
    if (fd < 0) { perror("open"); return 1; }
    write(fd, "0123456789", 10);

    char buf[8] = {0};
    ssize_t n = read(fd, buf, 4);
    printf("A %zd\n", n);

    lseek(fd, 2, SEEK_SET);
    n = read(fd, buf, 4);
    printf("B %zd %.*s\n", n, (int)n, buf);

    lseek(fd, -3, SEEK_END);
    n = read(fd, buf, 4);
    printf("C %zd %.*s\n", n, (int)n, buf);

    lseek(fd, 20, SEEK_SET);
    write(fd, "X", 1);
    struct stat st;
    fstat(fd, &st);
    printf("D size=%lld\n", (long long)st.st_size);

    close(fd);
    unlink("q01.txt");
    return 0;
}
