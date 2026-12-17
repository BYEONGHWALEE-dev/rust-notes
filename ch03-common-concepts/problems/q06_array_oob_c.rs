// 문제 q06 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 3.2 데이터 타입 > 유효하지 않은 배열 요소에 대한 접근
// 질문: (1) 이 코드는 컴파일될까? 실행하면 무엇이 출력될까?
//       (2) 같은 코드를 C로 int a[5] = {10, 20, 30, 40, 50}; 로 짜서 돌리면 어떻게 될 수 있나?
//       (3) Rust는 이 버그를 언제, 어떻게 막는가?
// Out Of Index를 실행해서 버그를 막는다.
fn main() {
    let a: [i32; 5] = [10, 20, 30, 40, 50];

    let sum_1= sum_index_for(&a);
    let sum_2= sum_index_while(&a);

    println!("{sum_1}, {sum_2}")

}

fn sum_index_for(list: &[i32]) -> i32 {

    let mut sum = 0;

    for index in (0..list.len()).rev() {
        sum += list[index];
    }
    
    return sum;
}

fn sum_index_while(list: &[i32]) -> i32 {

    let mut index = 0;
    let mut sum = 0;
    
    while index < list.len() {
        sum += list[index];
        index += 1;
    }

    return sum;
}