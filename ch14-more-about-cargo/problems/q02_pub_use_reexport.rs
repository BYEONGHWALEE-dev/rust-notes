// 문제 q02 — 유형: 컴파일될까? | 난이도: ★★☆ | 관련 절: 14.2 Crates.io에 크레이트 배포하기
// 실행: rustc --edition 2021 q02_pub_use_reexport.rs && ./q02_pub_use_reexport
// 질문: 이 파일은 컴파일되는가? 안 된다면 에러가 나는 줄(주석 번호)과 이유를 적어라.
//       (`art` 모듈을 "다른 크레이트"라고 생각하고 읽는다. 한 파일로 실행하려고 inline `mod`로 넣었다.)

mod art {
    pub use self::kinds::PrimaryColor;
    pub use self::utils::mix;

    pub mod kinds {
        pub enum PrimaryColor {
            Red,
            Yellow,
            Blue,
        }

        pub enum SecondaryColor {
            Orange,
            Green,
            Purple,
        }
    }

    pub mod utils {
        use super::kinds::*;

        pub fn mix(_c1: PrimaryColor, _c2: PrimaryColor) -> SecondaryColor {
            SecondaryColor::Orange
        }
    }
}

use art::mix;              // (1)
use art::PrimaryColor;     // (2)
use art::SecondaryColor;   // (3)
use art::kinds::PrimaryColor as Pc; // (4)

fn main() {
    let red = PrimaryColor::Red;
    let yellow = Pc::Yellow;
    let _orange: SecondaryColor = mix(red, yellow);
}
