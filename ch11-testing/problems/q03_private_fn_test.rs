// 문제 q03 — 유형: 컴파일될까? | 난이도: ★★☆ | 관련 절: 11.3 테스트 조직화
// 실행: rustc --edition 2021 --test q03_private_fn_test.rs && ./q03_private_fn_test
// 질문: 이 파일은 테스트 빌드에서 컴파일될까? 안 된다면 에러가 나는 줄과 이유를 적어라.
//       테스트 A와 테스트 B 중 어느 쪽이 문제인지, 둘 다인지, 둘 다 아닌지도 답하라.

mod math {
    pub fn add_two(a: i32) -> i32 {
        internal_adder(a, 2)
    }

    fn internal_adder(a: i32, b: i32) -> i32 {
        a + b
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        // 테스트 A
        #[test]
        fn internal_from_child_module() {
            assert_eq!(4, internal_adder(2, 2));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::math;

    // 테스트 B
    #[test]
    fn internal_from_crate_root() {
        assert_eq!(4, math::internal_adder(2, 2));
    }

    #[test]
    fn public_from_crate_root() {
        assert_eq!(4, math::add_two(2));
    }
}
