<!-- 문제 q03 — 유형: 계산 | 난이도: ★★★ | OSTEP 17.4 Buddy Allocation -->
# q03 — binary buddy allocator (손 계산)

64KB 공간(주소 0KB~64KB)을 binary buddy 로 관리한다. 같은 크기 블록이 여럿이면 주소가 낮은 블록을 쓴다.

1. 요청 A=7KB, B=20KB, C=3KB, D=9KB 를 차례로 처리한다. 각 요청이 받는 블록의 크기와 시작 주소는?
2. internal fragmentation 합계는 몇 KB 인가?
3. 시작 주소 a, 크기 s 인 블록의 buddy 주소를 비트 연산 한 줄로 쓰라. 40KB 에서 시작하는 8KB 블록의 buddy 는?
4. A 를 free 한다. 합쳐지나? 이어서 C 를 free 하면 어떤 순서로 몇 번 합쳐지고, 결과 free 블록은?
5. 이 상태에서 33KB 요청은 성공하나?
