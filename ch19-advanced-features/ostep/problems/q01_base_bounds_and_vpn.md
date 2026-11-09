<!-- 문제 q01 — 유형: 계산 | 난이도: ★☆☆ | OSTEP 15.3 Dynamic Relocation, 18.1 A Simple Example -->
# q01 — base and bounds 와 VPN/offset 분해 (손 계산)

## (a) base and bounds
base = 32KB(32768), bounds = 16KB(16384). bounds 는 "주소 공간 크기"로 해석한다(OSTEP 15.3 첫 번째 방식).
각 가상 주소의 물리 주소를 구하거나 fault 라고 답하라.

| VA | PA 또는 fault |
|---|---|
| 128 | |
| 1000 | |
| 15KB (15360) | |
| 16383 | |
| 16384 | |

## (b) 선형 페이지 테이블 (OSTEP 그림 18.2)
64바이트 주소 공간, 16바이트 페이지, page table = [VPN0→PFN3, VPN1→PFN7, VPN2→PFN5, VPN3→PFN2].

1. VA 는 몇 비트이고 VPN/offset 은 각각 몇 비트인가?
2. VA 5, 40, 63 을 2진수로 쪼개서 PA 를 구하라.

## (c) 실제 크기
VA = 0x12345678 (32비트).
1. 페이지 4KB 일 때 VPN 과 offset 은? (16진수)
2. 페이지 16KB 일 때(이 Mac 의 arm64 macOS 페이지 크기) VPN 과 offset 은?
3. Sv39(4KB 페이지)에서 offset 은 몇 비트인가? xv6 의 `PGSHIFT` 값은?
