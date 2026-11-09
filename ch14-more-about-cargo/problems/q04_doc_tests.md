<!-- 문제 q04 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 14.2 Crates.io에 크레이트 배포하기 -->
<!-- 실행: `cargo new my_math --lib` 후 아래 src/lib.rs로 바꾸고 `cargo test` -->

# 문제 q04 — 테스트로서의 문서화 주석

- 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 14.2 Crates.io에 크레이트 배포하기

## 상황

패키지 이름은 `my_math`, `src/lib.rs`는 다음과 같다.

````rust
/// 1을 더한다.
///
/// # Examples
///
/// ```
/// let x = my_math::add_one(5);
/// assert_eq!(6, x);
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}

/// 제곱한다.
///
/// # Examples
///
/// ```
/// assert_eq!(9, my_math::square(3));
/// ```
pub fn square(x: i32) -> i32 {
    x * x
}

/// 두 배로 만든다.
///
/// # Examples
///
/// ```
/// assert_eq!(8, double(4));
/// ```
pub fn double(x: i32) -> i32 {
    x * 2
}

/// 반으로 나눈다. 소수점 아래는 버린다.
pub fn half(x: i32) -> i32 {
    x / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_works() {
        assert_eq!(3, half(7));
    }
}
````

## 질문

1. `cargo test` 출력의 유닛 테스트 섹션(`Running unittests src/lib.rs`)에서 몇 개가 실행되고 결과는 어떤가?
2. `Doc-tests my_math` 섹션에서 몇 개의 테스트가 실행되는가? 각각 `ok`인지 `FAILED`인지 적고, 실패한 것이 있다면 실패 이유를 적어라.
3. `half`는 왜 문서 테스트 개수에 들어가지 않는가?
