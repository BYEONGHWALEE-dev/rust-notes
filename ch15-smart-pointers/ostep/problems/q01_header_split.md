<!-- 문제 q01 — 유형: 계산 | 난이도: ★★☆ | OSTEP 17.2 Tracking The Size / Embedding A Free List (그림 17.3~17.7) -->
# q01 — header 와 embedded free list (손 계산)

설정(OSTEP 17.2 와 같다): heap 은 가상 주소 16KB(16384)에서 시작하는 4096바이트.
free list 노드(`size` + `next`)는 8바이트, 할당 header(`size` + `magic`)도 8바이트. free 된 chunk 는 리스트 **맨 앞**에 넣고, coalescing 은 하지 않는다.

1. 초기화 직후 free chunk 하나의 `size` 필드 값은?
2. `malloc(100)` 을 세 번 부른다. 각각 돌려받는 포인터(주소)와, 매번 남는 큰 free chunk 의 `size` 는?
3. 두 번째 포인터를 `free` 한다. 이 chunk 의 header 는 어느 주소에서 시작하나? 리스트 `head` 가 가리키는 주소와 그 노드의 `next` 값은?
4. 이어서 첫 번째, 세 번째 포인터 순서로 `free` 한다. head 부터 따라간 노드 주소 순서는? free chunk 는 몇 개인가?
5. 이 상태에서 `malloc(3800)` 은 성공하나? 4번 상태를 완전히 coalescing 하면 남는 chunk 의 `size` 는? 그때 `malloc(3800)` 은?
