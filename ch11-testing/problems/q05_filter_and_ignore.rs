// 문제 q05 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 11.2 테스트 실행 방법 제어하기
// 실행: rustc --edition 2021 --test q05_filter_and_ignore.rs
//       ./q05_filter_and_ignore add
//       ./q05_filter_and_ignore tests
//       ./q05_filter_and_ignore --ignored
//       ./q05_filter_and_ignore hundred --ignored
// 질문: 네 번의 실행 각각에 대해 마지막 `test result:` 줄의
//       passed / failed / ignored / filtered out 숫자를 적어 보라.

pub fn add_two(a: i32) -> i32 {
    a + 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_two_and_two() {
        assert_eq!(4, add_two(2));
    }

    #[test]
    fn add_three_and_two() {
        assert_eq!(5, add_two(3));
    }

    #[test]
    fn one_hundred() {
        assert_eq!(102, add_two(100));
    }

    #[test]
    #[ignore]
    fn expensive_add() {
        let mut sum = 0;
        for i in 0..1000 {
            sum = add_two(sum) - 2 + i;
        }
        assert_eq!(499500, sum);
    }
}
