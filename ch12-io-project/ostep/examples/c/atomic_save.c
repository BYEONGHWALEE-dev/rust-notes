// OSTEP 39.6 fsync(), 39.7 Renaming Files — "임시 파일에 쓰고 fsync 후 rename"으로 원자적 교체
// rename(2)은 같은 파일 시스템 안에서 원자적이다: 크래시가 나도 이름은 옛 파일 아니면 새 파일을 가리킨다(중간 상태 없음).
// 컴파일·실행: cc -Wall -o /tmp/atomic_save atomic_save.c && (cd /tmp && ./atomic_save)
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

// 성공 0, 실패 -1(errno 유지). 실패하면 임시 파일을 지우고 원본은 건드리지 않는다.
static int atomic_write(const char *path, const char *tmp, const char *data) {
    int fd = open(tmp, O_CREAT | O_WRONLY | O_TRUNC, 0644);
    if (fd < 0) return -1;
    size_t len = strlen(data), done = 0;
    while (done < len) { // write는 일부만 쓸 수 있으므로 반복한다
        ssize_t n = write(fd, data + done, len - done);
        if (n < 0) goto fail;
        done += (size_t)n;
    }
    if (fsync(fd) < 0) goto fail; // 데이터가 디스크에 닿은 뒤에 이름을 바꾼다
    if (close(fd) < 0) { fd = -1; goto fail; }
    if (rename(tmp, path) < 0) { fd = -1; goto fail; }
    // rename(디렉토리 항목 변경)도 디스크에 남기려면 디렉토리를 fsync한다
    int dfd = open(".", O_RDONLY);
    if (dfd < 0) return -1;
    int rc = fsync(dfd);
    close(dfd);
    return rc;
fail:
    if (fd >= 0) close(fd);
    unlink(tmp);
    return -1;
}

static void show(const char *path) {
    struct stat st;
    char buf[64] = {0};
    int fd = open(path, O_RDONLY);
    if (fd < 0 || fstat(fd, &st) < 0) { perror(path); exit(1); }
    ssize_t n = read(fd, buf, sizeof(buf) - 1);
    close(fd);
    printf("%s: ino=%llu content=\"%.*s\"\n", path, (unsigned long long)st.st_ino, (int)(n > 0 ? n - 1 : 0), buf);
}

int main(void) {
    if (atomic_write("as_config.txt", "as_config.txt.tmp", "version=1\n") < 0) { perror("atomic_write"); return 1; }
    show("as_config.txt");
    if (atomic_write("as_config.txt", "as_config.txt.tmp", "version=2\n") < 0) { perror("atomic_write"); return 1; }
    show("as_config.txt"); // 내용과 함께 inode 번호도 바뀐다 = 새 파일이 이름을 넘겨받았다
    printf("tmp left? %s\n", access("as_config.txt.tmp", F_OK) == 0 ? "yes" : "no");
    unlink("as_config.txt");
    return 0;
}
