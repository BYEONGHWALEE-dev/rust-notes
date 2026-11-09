// 문제 q05 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 7.4 use 키워드로 경로를 스코프 안으로 가져오기 (as 키워드로 새로운 이름 제공하기)
// 질문: 이 코드는 컴파일되지 않는다. 에러를 예측하고, 서로 다른 방법 2가지 이상으로 고친 뒤 각 방법의 트레이드오프를 설명하라.
mod audio {
    pub fn play() {
        println!("audio play");
    }
}

mod video {
    pub fn play() {
        println!("video play");
    }
}

use audio::play;
use video::play;

fn main() {
    play();
}
