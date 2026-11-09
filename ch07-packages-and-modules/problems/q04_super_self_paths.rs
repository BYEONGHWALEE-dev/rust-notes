// 문제 q04 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 7.3 경로를 사용하여 모듈 트리의 아이템 참조하기 (super로 시작하는 상대 경로)
// 질문: 이 코드는 컴파일된다. 실행하면 무엇이 출력될까?
fn whoami() {
    println!("crate root");
}

mod a {
    pub fn whoami() {
        println!("a");
    }

    pub mod b {
        pub fn whoami() {
            println!("a::b");
        }

        pub fn call() {
            whoami();
            super::whoami();
            super::super::whoami();
            self::whoami();
            crate::a::whoami();
        }
    }
}

fn main() {
    a::b::call();
    whoami();
}
