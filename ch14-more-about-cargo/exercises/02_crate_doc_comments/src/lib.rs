// 과제 02 — 14.2 Crates.io에 크레이트 배포하기 (유용한 문서화 주석 만들기)
//
// TODO:
//   1. 파일 맨 위에 `//!` 크레이트 문서를 쓴다. 이 크레이트가 무엇을 하는지, 어떤 모듈이 있는지 적는다.
//   2. `shapes` 모듈 안쪽 맨 위에 `//!` 모듈 문서를 쓴다.
//   3. 공개 아이템마다 `///` 문서 주석을 쓴다. 최소 다음 절을 넣는다.
//        - `# Examples`: `assert_eq!`가 들어간 코드 블록 (문서 테스트로 돌아간다)
//        - `# Panics`: 패닉할 수 있는 함수에만
//   4. `cargo test`의 `Doc-tests ex02_crate_doc_comments` 부분에서 예제가 실행되는지 확인한다.
//   5. `cargo doc --open`으로 크레이트 첫 페이지와 `shapes` 모듈 페이지에 문서가 어떻게 보이는지 확인한다.
//   6. 일부러 예제의 기댓값을 틀리게 바꿔 문서 테스트가 실패하는 것도 확인한다.
// 주의: 문서 테스트는 크레이트 바깥에서 컴파일되므로 `ex02_crate_doc_comments::...` 경로로 불러야 한다.
//       이 TODO 주석 블록(// 주석)은 문서에 나오지 않는다. 다 쓴 뒤 지워도 된다.

pub fn add_one(x: i32) -> i32 {
    x + 1
}

pub fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("divide by zero");
    }
    a / b
}

pub mod shapes {
    pub struct Rectangle {
        pub width: u32,
        pub height: u32,
    }

    impl Rectangle {
        pub fn area(&self) -> u32 {
            self.width * self.height
        }
    }
}
