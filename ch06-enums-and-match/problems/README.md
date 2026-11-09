# 06장 연습 문제

확인: `rustc --edition 2021 problems/qNN_x.rs` (edition을 생략하면 2015로 컴파일된다. 이 장 문제는 결과가 같지만 2021을 권장). 정답은 `answers/qNN.md`.

| 번호 | 주제 | 유형 | 난이도 |
|---|---|---|---|
| [q01](q01_non_exhaustive_match.rs) | match의 철저함 | 컴파일될까? | ★☆☆ |
| [q02](q02_match_arm_order.rs) | match 갈래 순서와 포괄 패턴 | 출력 예측 | ★★☆ |
| [q03](q03_option_arithmetic.rs) | `Option<i32>`로 산술 연산 | 고쳐 보세요 | ★★☆ |
| [q04](q04_c_null_pointer.rs) | NULL 역참조 vs `Option` | C 대응 | ★★☆ |
| [q05](q05_match_moves_value.rs) | match 패턴 바인딩과 이동 | 컴파일될까? | ★★★ |
| [q06](q06_option_copy_if_let.rs) | `Option<i32>`의 Copy와 `if let ... else` | 출력 예측 | ★★☆ |
