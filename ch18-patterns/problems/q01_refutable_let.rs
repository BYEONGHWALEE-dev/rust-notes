// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | 관련 절: 18.2 반박 가능성: 패턴이 매칭에 실패할지의 여부
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜? (패턴이 쓰인 곳을 모두 검사하라)
fn sum_pair((a, b): (i32, i32)) -> i32 {
    a + b
}

fn main() {
    let (x, y) = (1, 2);
    println!("{}", sum_pair((x, y)));

    let point = Some(3);
    if let Some(p) = point {
        println!("p = {}", p);
    }

    let Some(q) = point;
    println!("q = {}", q);

    for (i, ch) in "ab".chars().enumerate() {
        println!("{} {}", i, ch);
    }
}
