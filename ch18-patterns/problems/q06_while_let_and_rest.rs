// 문제 q06 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 18.1 while let / for 루프, 18.3 ..로 값의 나머지 부분 무시하기
// 질문: 이 프로그램은 무엇을 출력할까? (공백까지 정확히)
fn main() {
    let mut stack = vec![(1, 'a'), (2, 'b'), (3, 'c')];
    while let Some((n, c)) = stack.pop() {
        if n == 2 {
            continue;
        }
        print!("{}{} ", c, n);
    }
    println!();

    let t = (1, 2, 3, 4, 5);
    let (first, .., last) = t;
    let (_, second, ..) = t;
    println!("{} {} {}", first, second, last);

    let v = vec![10, 20, 30];
    for (i, x) in v.iter().enumerate().skip(1) {
        print!("{}:{} ", i, x);
    }
    println!();
}
