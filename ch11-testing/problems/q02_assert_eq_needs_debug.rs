// 문제 q02 — 유형: 고쳐 보세요 | 난이도: ★☆☆ | 관련 절: 11.1 테스트 작성 방법
// 실행: rustc --edition 2021 --test q02_assert_eq_needs_debug.rs && ./q02_assert_eq_needs_debug
// 질문: 이 파일은 테스트 빌드에서 컴파일되지 않는다. 어느 줄에서 왜 실패하는지 적고,
//       서로 다른 방법 두 가지 이상으로 고친 뒤 각 방법의 트레이드오프를 비교해 보라.

#[derive(PartialEq)]
pub struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    pub fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_has_equal_sides() {
        let expected = Rectangle {
            width: 3,
            height: 3,
        };
        assert_eq!(Rectangle::square(3), expected);
    }
}
