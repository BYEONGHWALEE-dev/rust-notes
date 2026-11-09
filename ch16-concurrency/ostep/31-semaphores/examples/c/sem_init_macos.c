// OSTEP 31.1 Semaphores: A Definition — 자체 작성 예제
// OSTEP 코드는 이름 없는(unnamed) POSIX semaphore인 sem_init/sem_wait/sem_post를 쓴다.
// macOS는 sem_init을 지원하지 않는다(deprecated 경고 + 호출하면 -1, errno=ENOSYS).
// 그래서 macOS에서 OSTEP 31장 코드를 돌리려면 Linux에서 하거나, 아래 Rust 예제처럼
// mutex + condition variable로 semaphore를 직접 만들어야 한다(31.7 How To Implement Semaphores).
//
// 컴파일: cc -Wall -o sem_init_macos sem_init_macos.c -lpthread   (macOS에서는 deprecated 경고가 난다)
// 실행:   ./sem_init_macos
#include <errno.h>
#include <semaphore.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    sem_t s;
    int rc = sem_init(&s, 0, 1);
    if (rc != 0) {
        printf("sem_init failed: rc=%d errno=%d (%s)\n", rc, errno, strerror(errno));
        return 1;
    }
    sem_wait(&s);
    printf("sem_init ok, sem_wait passed\n");
    sem_post(&s);
    sem_destroy(&s);
    return 0;
}
