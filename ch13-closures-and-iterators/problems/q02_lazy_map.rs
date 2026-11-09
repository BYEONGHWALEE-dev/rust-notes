// 문제 q02 — 유형: 출력 예측 | 난이도: ★☆☆ | 관련 절: 13.2 반복자로 일련의 아이템들 처리하기
// 실행: rustc --edition 2021 q02_lazy_map.rs && ./q02_lazy_map
// 질문: (1) 이 프로그램은 컴파일되는가? 경고가 있다면 무엇에 대한 경고인가?
//       (2) 출력을 순서대로 모두 적어 보라.

fn main() {
    let v = vec![1, 2, 3];

    v.iter().map(|x| {
        println!("A: {x}");
        x * 2
    });

    println!("--");

    let doubled: Vec<i32> = v
        .iter()
        .map(|x| {
            println!("B: {x}");
            x * 2
        })
        .collect();

    println!("{:?}", doubled);
}
