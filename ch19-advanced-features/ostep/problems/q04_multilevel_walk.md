<!-- 문제 q04 — 유형: 계산 | 난이도: ★★★ | OSTEP 20.3 A Detailed Multi-Level Example (그림 20.5), Sv39 미리 보기 -->
# q04 — 2단계 페이지 테이블 워크 (손 계산)

그림 20.5 설정: 14비트 VA = VPN 8비트(PD index 4 + PT index 4) + offset 6비트.
- PD[0] → PT 페이지 @PFN 100, PD[15] → PT 페이지 @PFN 101, 나머지 PDE invalid
- @100: VPN0→10 r-x, VPN1→23 r-x, VPN4→80 rw-, VPN5→59 rw-
- @101: VPN254→55 rw-, VPN255→45 rw-

각 요청에 대해 PD index, PT index, 결과(PA 또는 fault 종류), TLB miss 일 때 페이지 테이블 메모리 참조 수를 적어라.

| 요청 | PD idx | PT idx | 결과 | PT 참조 수 |
|---|---|---|---|---|
| load 0x0105 | | | | |
| load 0x3FFF | | | | |
| load 0x0080 | | | | |
| load 0x2C40 | | | | |
| store 0x0047 | | | | |

추가:
1. 같은 VA 를 바로 다시 load 하면(TLB hit) 페이지 테이블 참조는 몇 번인가?
2. Sv39 VA 0x8000_1234 를 VPN[2], VPN[1], VPN[0], offset 으로 쪼개라. TLB miss 일 때 데이터까지 포함한 메모리 참조는 몇 번인가?
3. OSTEP Homework(paging-multilevel-translate.py) 질문 1: 2단계/3단계 페이지 테이블의 위치를 하드웨어가 알려면 레지스터가 몇 개 필요한가? RISC-V 에서 그 레지스터 이름은?
