# 과제 02 모범 답안 — 문서화 주석 직접 쓰기

> 검증: 미실행 (Rust 미설치 상태에서 작성. `cd exercises/02_crate_doc_comments && cargo test && cargo doc --open`으로 확인할 것)

## 바뀐 코드 (`src/lib.rs`, TODO 주석 블록 제거 후)

```rust
//! # ex02_crate_doc_comments
//!
//! 정수 계산 도우미와 간단한 도형 타입을 모은 연습용 크레이트다.
//!
//! - 최상위: [`add_one`], [`divide`] 같은 정수 함수
//! - [`shapes`] 모듈: 넓이를 구할 수 있는 도형 타입

/// 주어진 숫자에 1을 더한다.
///
/// # Examples
///
/// ```
/// let answer = ex02_crate_doc_comments::add_one(5);
///
/// assert_eq!(6, answer);
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}

/// `a`를 `b`로 나눈 몫을 돌려준다. 소수점 아래는 버린다.
///
/// # Examples
///
/// ```
/// assert_eq!(3, ex02_crate_doc_comments::divide(7, 2));
/// ```
///
/// # Panics
///
/// `b`가 0이면 패닉한다.
pub fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("divide by zero");
    }
    a / b
}

pub mod shapes {
    //! 넓이를 구할 수 있는 도형 타입.

    /// 너비와 높이를 가진 직사각형.
    ///
    /// # Examples
    ///
    /// ```
    /// use ex02_crate_doc_comments::shapes::Rectangle;
    ///
    /// let r = Rectangle { width: 3, height: 4 };
    /// assert_eq!(12, r.area());
    /// ```
    pub struct Rectangle {
        pub width: u32,
        pub height: u32,
    }

    impl Rectangle {
        /// 넓이(`width * height`)를 돌려준다.
        pub fn area(&self) -> u32 {
            self.width * self.height
        }
    }
}
```

## 예상 결과

- `cargo test`: 유닛 테스트 0개, `Doc-tests ex02_crate_doc_comments`에서 문서 테스트 3개(`add_one`, `divide`, `shapes::Rectangle`) 통과.
- `cargo doc --open`: 크레이트 첫 페이지 상단에 `//!` 내용이 나오고, 모듈 목록의 `shapes` 옆에 `넓이를 구할 수 있는 도형 타입.` 요약이 붙는다.
- 일부러 `assert_eq!(7, answer)`로 바꾸면 `cargo test`의 Doc-tests 부분에서 해당 예제가 `FAILED`로 나오고 전체 결과가 실패한다.

## 해설

- `///`는 바로 다음 아이템을, `//!`는 그 주석을 담고 있는 아이템(파일 맨 위면 크레이트, `mod` 블록 안쪽 맨 위면 그 모듈)을 설명한다.
- 문서 테스트는 크레이트를 외부에서 쓰는 것처럼 별도 크레이트로 컴파일된다. 그래서 `add_one(5)`가 아니라 `ex02_crate_doc_comments::add_one(5)`나 `use` 경로를 써야 한다. 패키지 이름의 `-`는 크레이트 이름에서 `_`로 바뀐다(이 패키지는 처음부터 `_`).
- `# Panics`는 실행되는 절이 아니라 관례적인 제목이다. 책이 소개한 다른 절로 `# Errors`(`Result`를 돌려줄 때), `# Safety`(`unsafe` 함수)가 있다.
- ``[`add_one`]`` 같은 대괄호 링크는 rustdoc의 intra-doc link다. 책 범위 밖이지만 문서에서 링크로 렌더링된다. 쓰지 않아도 과제에는 지장 없다.
