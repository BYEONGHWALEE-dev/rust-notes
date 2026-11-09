# 19장 직접 출제 문제

확인: `rustc problems/qNN_x.rs` (외부 crate 없음, 파일 하나로 컴파일). 정답은 `answers/qNN.md`.

| 번호 | 파일 | 주제 | 유형 | 난이도 |
|---|---|---|---|---|
| q01 | [q01_raw_pointer_deref.rs](q01_raw_pointer_deref.rs) | 원시 포인터 생성 vs 역참조 | 컴파일될까? | ★☆☆ |
| q02 | [q02_c_overlapping_mut.rs](q02_c_overlapping_mut.rs) | 겹치는 가변 포인터 vs `split_at_mut` | C 대응 | ★★☆ |
| q03 | [q03_fully_qualified.rs](q03_fully_qualified.rs) | 같은 이름 메서드와 완전 정규화 문법 | 출력 예측 | ★★☆ |
| q04 | [q04_orphan_rule.rs](q04_orphan_rule.rs) | 고아 규칙과 뉴타입 패턴 | 고쳐 보세요 | ★★☆ |
| q05 | [q05_operator_overloading.rs](q05_operator_overloading.rs) | `Add`와 `Add<Rhs>` 연산자 오버로딩 | 출력 예측 | ★★☆ |
| q06 | [q06_closures_in_if_else.rs](q06_closures_in_if_else.rs) | 조건에 따라 다른 클로저 반환 | 고쳐 보세요 | ★★★ |
| q07 | [q07_fn_pointers.rs](q07_fn_pointers.rs) | 함수 포인터, 클로저, 배리언트 생성자 | 출력 예측 | ★★☆ |
| q08 | [q08_c_macro_square.rs](q08_c_macro_square.rs) | C `#define` vs `macro_rules!` | C 대응 | ★★★ |
