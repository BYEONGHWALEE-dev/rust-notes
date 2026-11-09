# 07장 연습 문제

모든 문제는 인라인 `mod` 블록으로 작성한 단일 파일이다.
확인: `rustc --edition 2021 problems/qNN_x.rs` (edition을 생략하면 2015로 컴파일되어 에러 문구가 조금 다를 수 있다). 정답은 `answers/qNN.md`.

| 번호 | 주제 | 유형 | 난이도 |
|---|---|---|---|
| [q01](q01_private_function.rs) | 공개 모듈 안의 비공개 함수 | 컴파일될까? | ★☆☆ |
| [q02](q02_pub_struct_vs_enum.rs) | `pub enum`과 `pub struct`의 차이 | 컴파일될까? | ★★☆ |
| [q03](q03_use_scope.rs) | `use`의 스코프 | 고쳐 보세요 | ★★☆ |
| [q04](q04_super_self_paths.rs) | `self`, `super`, `crate` 경로 | 출력 예측 | ★★☆ |
| [q05](q05_use_name_conflict.rs) | `use` 이름 충돌과 `as` | 고쳐 보세요 | ★★☆ |
| [q06](q06_c_struct_encapsulation.rs) | 비공개 필드 vs C opaque pointer | C 대응 | ★★☆ |
