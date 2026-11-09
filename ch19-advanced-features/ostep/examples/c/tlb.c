// tlb.c — OSTEP 19장 Homework (Measurement): 페이지 수를 늘려 가며 접근 1회당 시간을 잰다.
// OSTEP 19.2(공간 지역성), Homework 질문 1~7, 그림 19.5와 같은 그래프를 얻는 것이 목표.
//
// 컴파일:  cc -Wall -O2 -o <scratchpad>/tlb tlb.c
// 실행:    ./tlb                 # 1, 2, 4, ... 8192 페이지를 차례로 측정 (sweep)
//          ./tlb <pages> <trials> # 페이지 수와 반복 횟수를 직접 지정
// 출력 열: same-offset(OSTEP 원래 방식, 매 페이지 offset 0) / spread(페이지마다 cache line 하나씩 밀기)
//
// 주의: 결과는 CPU·OS·페이지 크기·전원 상태에 따라 다르다. macOS에는 스레드를 한 CPU에
// 고정하는(pinning) API가 없어서(Linux의 sched_setaffinity 같은 것) 코어 이동의 영향을 막지 못한다.
// 페이지마다 int 하나만 건드리므로 페이지 수가 커지면 데이터 캐시 miss도 섞인다.

#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <unistd.h>

static double now_ns(void) {
    struct timespec ts;
    // gettimeofday는 마이크로초 단위라서 짧은 루프를 재기에 거칠다(Homework 질문 1).
    if (clock_gettime(CLOCK_MONOTONIC_RAW, &ts) != 0) {
        perror("clock_gettime");
        exit(1);
    }
    return (double)ts.tv_sec * 1e9 + (double)ts.tv_nsec;
}

// spread가 0이면 OSTEP 원래 방식대로 매 페이지 offset 0만 건드린다. 이러면 모든 접근이 같은
// L1 cache set에 몰려서, TLB miss가 아니라 cache conflict miss 때문에 시간이 뛸 수 있다.
// spread가 1이면 페이지마다 64바이트(cache line)씩 offset을 밀어 set을 흩뜨린다.
static double measure(long pagesize, long npages, long trials, int spread) {
    long jump = pagesize / (long)sizeof(int);
    long line = 64 / (long)sizeof(int);
    int *a = calloc((size_t)(npages * jump), sizeof(int));
    if (a == NULL) {
        perror("calloc");
        exit(1);
    }
    long *idx = malloc((size_t)npages * sizeof(long));
    if (idx == NULL) {
        perror("malloc");
        exit(1);
    }
    for (long p = 0; p < npages; p++)
        idx[p] = p * jump + (spread ? (p * line) % jump : 0);

    // 첫 접근의 demand zeroing·page fault 비용을 측정에서 빼려고 미리 한 번씩 건드린다(질문 7).
    for (long p = 0; p < npages; p++)
        a[idx[p]] = 0;

    double start = now_ns();
    for (long t = 0; t < trials; t++) {
        for (long p = 0; p < npages; p++)
            a[idx[p]] += 1;
    }
    double end = now_ns();

    // 결과를 사용해야 컴파일러가 루프를 지우지 못한다(질문 5).
    long sum = 0;
    for (long p = 0; p < npages; p++)
        sum += a[idx[p]];
    if (sum != npages * trials) {
        fprintf(stderr, "unexpected sum %ld\n", sum);
        exit(1);
    }
    free(idx);
    free(a);
    return (end - start) / (double)(npages * trials);
}

int main(int argc, char *argv[]) {
    long pagesize = sysconf(_SC_PAGESIZE);
    if (pagesize <= 0) {
        perror("sysconf");
        return 1;
    }
    printf("page size = %ld bytes\n", pagesize);

    if (argc == 3) {
        long npages = atol(argv[1]);
        long trials = atol(argv[2]);
        if (npages <= 0 || trials <= 0) {
            fprintf(stderr, "usage: %s <pages> <trials>\n", argv[0]);
            return 1;
        }
        printf("%ld pages, %ld trials: same-offset %.2f ns/access, spread %.2f ns/access\n",
               npages, trials, measure(pagesize, npages, trials, 0),
               measure(pagesize, npages, trials, 1));
        return 0;
    }

    printf("%8s %12s %12s\n", "pages", "same-offset", "spread");
    for (long npages = 1; npages <= 8192; npages *= 2) {
        // 측정마다 총 접근 수를 약 2^26으로 맞춰 타이머 해상도 영향을 줄인다.
        long trials = (1L << 26) / npages;
        printf("%8ld %12.2f %12.2f\n", npages, measure(pagesize, npages, trials, 0),
               measure(pagesize, npages, trials, 1));
    }
    return 0;
}
