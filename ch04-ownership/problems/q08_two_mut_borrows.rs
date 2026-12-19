// 문제 q08 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 4.2 참조와 대여 > 가변 참조자
// 질문: 컴파일되지 않는다. 몇 번째 줄에서 왜 실패하는지 설명하고, 서로 다른 방법 두 가지 이상으로
//       고친 뒤 트레이드오프를 적어라. (출력은 a_x_x 가 되어야 한다)
// 두 가변 참조가 살아있는 기간이 겹치는 순간 금지이다.
// fn add_suffix(s: &mut String) {
//     s.push_str("_x");
// }

// fn main() {
//     let mut s = String::from("a");

//     let r1 = &mut s;
//     let r2 = &mut s; // 가변 참조 Rul: 불변참조, 다른 가변참조가 있으면 안됨. 하지만 선언은 가능

//     add_suffix(r1); // r2 가 있음에도 불구하고, r1을 사용 -> 여기서 compile 에러(r1, r2 같이 살아있음.)
//     add_suffix(r2); 

//     println!("{s}");
// }

fn add_suffix(s: &mut String) {
    s.push_str("_X");
}

fn main() {
    let mut s = String::from("a");

    let r1 = &mut s;
    add_suffix(r1);
    
    let r2 = &mut s;
    add_suffix(r2);

    println!("{s}");
}
