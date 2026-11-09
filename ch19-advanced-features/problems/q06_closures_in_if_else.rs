// 문제 q06 — 유형: 고쳐 보세요 | 난이도: ★★★ | 관련 절: 19.4 고급 함수와 클로저 (클로저 반환하기)
// 질문: 조건에 따라 다른 클로저를 돌려주려 한다. 이 코드는 컴파일되지 않는다.
//       몇 번째 줄에서 왜 막히는지 설명하고, 해법을 2가지 이상 제시하라. 고친 뒤의 출력은?
fn make_adjuster(add: bool, n: i32) -> impl Fn(i32) -> i32 {
    if add {
        move |x| x + n
    } else {
        move |x| x - n
    }
}

fn main() {
    let inc = make_adjuster(true, 3);
    let dec = make_adjuster(false, 3);
    println!("{} {}", inc(10), dec(10));
}
