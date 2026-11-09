// OSTEP 39.3–39.13: open/write/close, read, lseek, fstat, link(하드 링크), unlink, mkdir, opendir/readdir, rmdir
// 컴파일·실행: cc -Wall -o /tmp/fs_basics fs_basics.c && (cd /tmp && ./fs_basics)
//   현재 디렉토리에 fsb_* 파일을 만들었다가 지운다.
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static void die(const char *what) {
    perror(what);
    exit(1);
}

static void show_stat(const char *path) {
    struct stat st;
    if (stat(path, &st) < 0) die("stat");
    printf("  stat %-10s size=%lld nlink=%d ino=%llu\n", path, (long long)st.st_size, (int)st.st_nlink,
           (unsigned long long)st.st_ino);
}

int main(void) {
    // 39.3 Creating Files: 새 파일은 가장 낮은 빈 fd(보통 3)를 받는다
    int fd = open("fsb_a.txt", O_CREAT | O_WRONLY | O_TRUNC, 0644);
    if (fd < 0) die("open");
    printf("open -> fd %d\n", fd);
    const char *msg = "hello world\n";
    ssize_t n = write(fd, msg, strlen(msg)); // 39.4: 쓴 바이트 수를 돌려준다. 요청보다 적을 수 있다
    printf("write -> %zd\n", n);
    if (close(fd) < 0) die("close");

    // 39.4–39.5: read는 현재 offset에서 읽고 offset을 옮긴다. lseek은 offset만 바꾼다(디스크 seek 아님)
    fd = open("fsb_a.txt", O_RDONLY);
    if (fd < 0) die("open");
    char buf[32] = {0};
    n = read(fd, buf, 5);
    printf("read 5 -> %zd \"%.*s\"\n", n, (int)n, buf);
    off_t off = lseek(fd, 6, SEEK_SET);
    n = read(fd, buf, sizeof(buf));
    printf("lseek 6 -> %lld, read -> %zd \"%.*s\"\n", (long long)off, n, (int)(n > 0 ? n - 1 : 0), buf);
    n = read(fd, buf, sizeof(buf));
    printf("read at EOF -> %zd\n", n);
    close(fd);

    // 39.8 stat, 39.13 하드 링크: 이름 두 개가 같은 inode를 가리킨다. unlink는 이름 하나를 지우고 nlink를 줄인다
    show_stat("fsb_a.txt");
    if (link("fsb_a.txt", "fsb_b.txt") < 0) die("link");
    printf("link fsb_a.txt fsb_b.txt\n");
    show_stat("fsb_a.txt");
    if (unlink("fsb_a.txt") < 0) die("unlink");
    printf("unlink fsb_a.txt\n");
    show_stat("fsb_b.txt");
    if (unlink("fsb_b.txt") < 0) die("unlink");
    printf("unlink fsb_b.txt (nlink 0, 연 fd도 없음 -> inode와 데이터 블록 해제)\n");

    // 39.10–39.12 디렉토리: mkdir, readdir, rmdir(비어 있어야 성공)
    if (mkdir("fsb_dir", 0755) < 0) die("mkdir");
    int f = open("fsb_dir/x", O_CREAT | O_WRONLY, 0644);
    if (f < 0) die("open");
    close(f);
    if (rmdir("fsb_dir") < 0) printf("rmdir non-empty -> -1 (%s)\n", strerror(errno));
    DIR *dp = opendir("fsb_dir");
    if (!dp) die("opendir");
    struct dirent *d;
    int count = 0;
    while ((d = readdir(dp)) != NULL) count++;
    closedir(dp);
    printf("readdir fsb_dir -> %d entries (., .., x)\n", count);
    unlink("fsb_dir/x");
    if (rmdir("fsb_dir") < 0) die("rmdir");
    printf("rmdir empty -> ok\n");
    return 0;
}
