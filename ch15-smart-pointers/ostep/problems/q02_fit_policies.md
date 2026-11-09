<!-- 문제 q02 — 유형: 계산 | 난이도: ★★☆ | OSTEP 17.3 Basic Strategies (Best / Worst / First Fit) -->
# q02 — best / worst / first fit (손 계산)

free list(주소 순서, header 무시): `[0,20] -> [30,50] -> [90,10]` (`[시작, 크기]`).
요청 `alloc(10)`, `alloc(25)`, `alloc(15)`, `alloc(20)` 을 차례로 처리한다. free 는 없다.
chunk 를 고르면 **앞부분**을 떼어 준다(splitting). 크기가 같은 후보가 여럿이면 주소가 낮은 쪽을 고른다.

1. first fit, best fit, worst fit 각각에 대해 매 요청의 반환 주소(실패면 NULL)와 그 뒤 free list 를 적어라.
2. 어느 정책이 네 요청을 모두 성공시키나? 이 입력에서 왜 그런가?
3. 각 정책이 요청 하나당 살펴보는 free chunk 수는? (first fit 의 장점)
4. 정책 하나가 항상 이기는 입력이 있나? 반례를 하나 만들어 보라.
