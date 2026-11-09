# 17장 직접 출제 문제

확인: `rustc problems/qNN_x.rs` (외부 crate 없음, 파일 하나로 컴파일). 정답은 `answers/qNN.md`.

| 번호 | 파일 | 주제 | 유형 | 난이도 |
|---|---|---|---|---|
| q01 | [q01_object_safety.rs](q01_object_safety.rs) | `Self`를 반환하는 메서드와 `dyn Trait` | 컴파일될까? | ★★☆ |
| q02 | [q02_default_method_dispatch.rs](q02_default_method_dispatch.rs) | 기본 메서드 + 동적 디스패치 | 출력 예측 | ★★☆ |
| q03 | [q03_generic_vs_trait_object.rs](q03_generic_vs_trait_object.rs) | 제네릭 `Screen<T>`에 여러 타입 담기 | 고쳐 보세요 | ★★☆ |
| q04 | [q04_private_field.rs](q04_private_field.rs) | 캡슐화: 비공개 필드 접근 | 컴파일될까? | ★☆☆ |
| q05 | [q05_typestate_moved.rs](q05_typestate_moved.rs) | 타입 상태 패턴과 이동 | 컴파일될까? | ★★☆ |
| q06 | [q06_c_vtable_missing_method.rs](q06_c_vtable_missing_method.rs) | C 함수 포인터 구조체 vs 트레이트 구현 누락 | C 대응 | ★★☆ |
| q07 | [q07_state_pattern_trace.rs](q07_state_pattern_trace.rs) | 상태 패턴 실행 추적 | 출력 예측 | ★★★ |
