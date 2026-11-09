// 문제 q06 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 16.3 공유 상태 동시성 (Mutex<T>의 API)
// 질문: (1) 아래 C 함수를 같은 스레드에서 세 번 연달아 호출하면 어떻게 되나?
//       (2) 같은 일을 하는 Rust 프로그램은 무엇을 출력할까?
//
// /* C (pthread) */
// pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
// int stock = 1;
//
// int take_if_positive(void) {
//     pthread_mutex_lock(&lock);
//     if (stock <= 0) {
//         return 0;
//     }
//     stock -= 1;
//     pthread_mutex_unlock(&lock);
//     return 1;
// }
//
// int main(void) {
//     printf("%d\n", take_if_positive());
//     printf("%d\n", take_if_positive());
//     printf("%d\n", take_if_positive());
//     printf("%d\n", stock);
// }

use std::sync::Mutex;

fn take_if_positive(stock: &Mutex<i32>) -> bool {
    let mut guard = stock.lock().unwrap();
    if *guard <= 0 {
        return false;
    }
    *guard -= 1;
    true
}

fn main() {
    let stock = Mutex::new(1);

    println!("{}", take_if_positive(&stock));
    println!("{}", take_if_positive(&stock));
    println!("{}", take_if_positive(&stock));
    println!("{}", *stock.lock().unwrap());
}
