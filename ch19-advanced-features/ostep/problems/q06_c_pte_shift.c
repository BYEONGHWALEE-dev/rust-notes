// 문제 q06 — 유형: C 대응 | 난이도: ★★☆ | OSTEP 18.3 What's Actually In The Page Table? (+ Sv39 미리 보기)
// 질문:
//   1) 아래 프로그램의 출력 세 줄을 예측하라. (pa = 0x8_0020_1000, 4GB 보다 큰 물리 주소)
//   2) make_pte 와 is_writable 에 숨은 버그를 하나씩 찾아라. 컴파일러 경고가 나오나?
//   3) 같은 코드를 Rust 로 옮기면 두 버그는 각각 어떻게 되나? (컴파일 에러? 다른 의미?)
// 컴파일: cc -Wall -o <scratchpad>/q06 q06_c_pte_shift.c && <scratchpad>/q06
//
// PTE 배치는 Sv39 를 따른다: V=bit0, R=bit1, W=bit2, X=bit3, PPN=bit10..53, PA = PPN << 12.

#include <stdio.h>
#include <stdint.h>

#define PTE_V (1 << 0)
#define PTE_R (1 << 1)
#define PTE_W (1 << 2)

uint64_t make_pte(uint64_t pa, int flags) {
    unsigned int ppn = pa >> 12;
    return (ppn << 10) | flags;
}

uint64_t pte_to_pa(uint64_t pte) {
    return (pte >> 10) << 12;
}

int is_writable(uint64_t pte) {
    return pte & PTE_W != 0;
}

int main(void) {
    uint64_t pa = 0x800201000ULL;
    uint64_t rw = make_pte(pa, PTE_V | PTE_R | PTE_W);
    uint64_t ro = make_pte(pa, PTE_V | PTE_R);

    printf("pte = %#llx\n", (unsigned long long)rw);
    printf("pa back = %#llx (expected %#llx)\n", (unsigned long long)pte_to_pa(rw),
           (unsigned long long)pa);
    printf("writable: rw=%d ro=%d\n", is_writable(rw), is_writable(ro));
    return 0;
}
