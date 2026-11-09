# 10장 연습 문제

확인: `rustc --edition 2021 problems/qNN_x.rs` (edition을 생략하면 2015로 컴파일된다. 이 장 문제는 결과가 같지만 2021을 권장). 정답은 `answers/qNN.md`.
q04~q08은 라이프타임 문제다.

| 번호 | 주제 | 유형 | 난이도 |
|---|---|---|---|
| [q01](q01_generic_without_bound.rs) | 트레이트 바운드 없는 제네릭 비교 | 컴파일될까? | ★☆☆ |
| [q02](q02_default_method.rs) | 트레이트 기본 구현과 재정의 | 출력 예측 | ★★☆ |
| [q03](q03_impl_trait_two_types.rs) | `impl Trait` 반환에 두 타입 | 고쳐 보세요 | ★★☆ |
| [q04](q04_lifetime_elision.rs) | 라이프타임 생략 규칙 세 가지 | 컴파일될까? | ★★☆ |
| [q05](q05_lifetime_one_param.rs) | 한쪽 매개변수에만 `'a` | 컴파일될까? | ★★★ |
| [q06](q06_return_local_ref.rs) | 지역 변수의 참조 반환 | 고쳐 보세요 | ★★☆ |
| [q07](q07_c_dangling_struct_ref.rs) | 참조를 담은 구조체 vs C use-after-free | C 대응 | ★★☆ |
| [q08](q08_bounds_and_lifetimes.rs) | 조건부 메서드 구현, 제네릭+라이프타임 | 출력 예측 | ★★★ |
