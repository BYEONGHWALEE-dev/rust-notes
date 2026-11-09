// 문제 q02 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 19.1 안전하지 않은 코드를 감싸는 안전한 추상화 만들기
// 질문: (1) 아래 C 함수를 arr = {1,2,3,4,5,6}, n = 6으로 부르면 결과 배열은?
//       (2) 배열을 두 부분으로 나눠 각각 가변으로 쓰려는 아래 Rust 코드는 컴파일될까?
//           안 된다면 몇 번째 줄에서 왜? 그리고 어떻게 고치나?
//
// /* C */
// void scale_halves(int *arr, int n) {
//     int *left  = arr;
//     int *right = arr + n / 2 - 1;
//     for (int i = 0; i < n / 2; i++) {
//         left[i]  *= 2;
//         right[i] *= 10;
//     }
// }

fn main() {
    let mut arr = [1, 2, 3, 4, 5, 6];

    let left = &mut arr[..3];
    let right = &mut arr[3..];

    left[0] *= 2;
    right[0] *= 10;

    println!("{:?}", arr);
}
