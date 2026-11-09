// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | 관련 절: 7.3 경로를 사용하여 모듈 트리의 아이템 참조하기
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
mod front_of_house {
    pub mod hosting {
        fn add_to_waitlist() {
            println!("대기 명단에 추가");
        }
    }
}

fn main() {
    front_of_house::hosting::add_to_waitlist();
}
