// 문제 q05 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 5.3 메서드 문법 > 메서드 정의하기
// 질문: 컴파일되지 않는다. 몇 번째 줄에서 왜 실패하는지 설명하고, 서로 다른 방법 두 가지 이상으로
//       고친 뒤 트레이드오프를 적어라. (두 println! 모두 원래 의도대로 출력되어야 한다)
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn into_square(self) -> Rectangle {
        let side = if self.width > self.height {
            self.width
        } else {
            self.height
        };
        Rectangle {
            width: side,
            height: side,
        }
    }
}

fn main() {
    let rect = Rectangle {
        width: 3,
        height: 5,
    };
    let sq = rect.into_square();

    println!("square: {}x{}", sq.width, sq.height);
    println!("original: {}x{}", rect.width, rect.height);
}
