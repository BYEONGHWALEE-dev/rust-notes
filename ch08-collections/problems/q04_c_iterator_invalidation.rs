// 문제 q04 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 8.1 벡터에 여러 값의 목록 저장하기 (벡터 요소들 읽기, 벡터 값에 대해 반복하기)
// 질문: 아래 C 코드와 같은 일을 하는 Rust 코드다.
//   C:  int *arr = malloc(3 * sizeof(int)); size_t len = 3, cap = 3; /* arr = {1, 2, 3} */
//       int *p = &arr[0];
//       for (size_t i = 0; i < len; i++) {
//           if (arr[i] == 2) { cap *= 2; arr = realloc(arr, cap * sizeof(int)); arr[len++] = 4; }
//       }
//       printf("%d\n", *p);
// (1) C 버전에서 *p는 무엇을 가리킬까? (2) 이 Rust 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];

    for x in &v {
        if *x == 2 {
            v.push(4);
        }
    }

    println!("{}", first);
}
