# 08장 연습 문제

확인: `rustc --edition 2021 problems/qNN_x.rs` (edition을 생략하면 2015로 컴파일된다. 이 장 문제는 결과가 같지만 2021을 권장). 정답은 `answers/qNN.md`.
HashMap 순회 순서는 실행마다 달라질 수 있으므로 순회 출력을 맞히는 문제는 내지 않았다.

| 번호 | 주제 | 유형 | 난이도 |
|---|---|---|---|
| [q01](q01_vec_borrow_nll.rs) | 벡터 대여와 NLL | 컴파일될까? | ★★☆ |
| [q02](q02_string_concat_utf8.rs) | `String` 연결과 UTF-8 길이 | 출력 예측 | ★★☆ |
| [q03](q03_string_index.rs) | 문자열 정수 인덱싱 | 고쳐 보세요 | ★★☆ |
| [q04](q04_c_iterator_invalidation.rs) | 반복 중 `push`, `realloc` dangling pointer | C 대응 | ★★☆ |
| [q05](q05_hashmap_entry.rs) | `insert` 덮어쓰기와 `entry().or_insert()` | 출력 예측 | ★★☆ |
| [q06](q06_hashmap_ownership.rs) | 해시맵과 소유권 | 고쳐 보세요 | ★☆☆ |
| [q07](q07_entry_borrow.rs) | `or_insert`가 돌려준 `&mut`과 대여 충돌 | 컴파일될까? | ★★★ |
