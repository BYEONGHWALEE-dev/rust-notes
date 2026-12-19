// 문제 q05 — 유형: 출력 예측 | 난이도: ★★☆ | OSTEP 14.4 Forgetting to Initialize / 14.6 Other Calls(calloc)
// 질문: 컴파일될까? 된다면 실행 결과(출력과 종료 방식)는?
//       C의 `int *a = malloc(4 * sizeof(int)); printf("%d\n", a[0]);`와 무엇이 다른가?
// fn main() {
//     let zeroed = vec![0i32; 4];
//     println!("zeroed[0] = {}", zeroed[0]);

//     let reserved: Vec<i32> = Vec::with_capacity(4);
//     println!("len = {}, cap >= 4: {}", reserved.len(), reserved.capacity() >= 4);
//     println!("reserved[0] = {}", reserved[0]);
// }

// Without Panic Version
fn main() {
    let zeroed = vec![0i32; 4];

    let reserved: Vec<i32> = Vec::with_capacity(4);
    println!("len = {}, cap >= 4: {}", reserved.len(), reserved.capacity() >= 4);
    
    match reserved.get(0) {
        Some(val) => println!("값: {}", val),
        None => println!("Nothing")
    }
}