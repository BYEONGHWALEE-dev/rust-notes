# 18장 직접 출제 문제

확인: `rustc problems/qNN_x.rs` (외부 crate 없음, 파일 하나로 컴파일). 정답은 `answers/qNN.md`.

| 번호 | 파일 | 주제 | 유형 | 난이도 |
|---|---|---|---|---|
| q01 | [q01_refutable_let.rs](q01_refutable_let.rs) | 패턴이 쓰이는 곳과 반박 가능성 | 컴파일될까? | ★☆☆ |
| q02 | [q02_match_guard_shadow.rs](q02_match_guard_shadow.rs) | 매치 가드, 다중 패턴, 변수 가림 | 출력 예측 | ★★★ |
| q03 | [q03_at_binding_nested.rs](q03_at_binding_nested.rs) | 구조체 배리언트 해체와 `@` 바인딩 | 출력 예측 | ★★☆ |
| q04 | [q04_partial_move_in_match.rs](q04_partial_move_in_match.rs) | `match`에서의 부분 이동 | 고쳐 보세요 | ★★☆ |
| q05 | [q05_u8_range_exhaustive.rs](q05_u8_range_exhaustive.rs) | 정수 범위 패턴과 철저성 | 컴파일될까? | ★★☆ |
| q06 | [q06_while_let_and_rest.rs](q06_while_let_and_rest.rs) | `while let`, `..`, `_` | 출력 예측 | ★★☆ |
| q07 | [q07_c_switch_fallthrough.rs](q07_c_switch_fallthrough.rs) | C `switch` fall-through vs `match` | C 대응 | ★★☆ |
