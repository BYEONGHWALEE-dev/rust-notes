// 문제 q03 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 13.2 반복자로 일련의 아이템들 처리하기
// 실행: rustc --edition 2021 q03_adapter_order.rs && ./q03_adapter_order
// 질문: 출력을 순서대로 모두 적어 보라. `filter`가 4번 먼저 다 돌고 `map`이 도는가,
//       아니면 다른 순서인가?

fn main() {
    let v = vec![1, 2, 3, 4];

    let mut iter = v
        .into_iter()
        .filter(|x| {
            println!("filter {x}");
            x % 2 == 0
        })
        .map(|x| {
            println!("map {x}");
            x * 10
        });

    println!("start");
    println!("first = {:?}", iter.next());

    let rest: Vec<i32> = iter.collect();
    println!("rest = {:?}", rest);
}
