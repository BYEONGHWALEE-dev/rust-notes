// 문제 q01 — 유형: 컴파일될까? | 난이도: ★★☆ | 관련 절: 8.1 벡터에 여러 값의 목록 저장하기 (벡터 요소들 읽기)
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜? (push가 두 번 있다. 각각 따져 보라)
fn main() {
    let mut v = vec![1, 2, 3];

    let first = &v[0];
    println!("first = {}", first);
    v.push(4);

    let last = v.last();
    v.push(5);
    println!("{:?}", last);
}
