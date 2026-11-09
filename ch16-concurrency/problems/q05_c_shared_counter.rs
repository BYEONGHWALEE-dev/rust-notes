// 문제 q05 — 유형: C 대응 | 난이도: ★★★ | 관련 절: 16.1 스레드 / 16.3 공유 상태 동시성
// 질문: (1) 아래 C 코드는 무엇을 출력하려 했고, 실제로는 어떤 버그가 있나?
//       (2) 그 아래 Rust 코드는 컴파일될까? 된다면 무엇을 출력할까? 그 이유는?
//       (3) C 코드의 의도(4000 출력)를 Rust에서 올바르게 구현하려면?
//
// /* C (pthread) */
// #include <pthread.h>
// #include <stdio.h>
//
// int counter = 0;
//
// void *work(void *arg) {
//     for (int i = 0; i < 1000; i++)
//         counter++;
//     return NULL;
// }
//
// int main(void) {
//     pthread_t t[4];
//     for (int i = 0; i < 4; i++) pthread_create(&t[i], NULL, work, NULL);
//     for (int i = 0; i < 4; i++) pthread_join(t[i], NULL);
//     printf("counter = %d\n", counter);
//     return 0;
// }

use std::thread;

fn main() {
    let mut counter = 0;
    let mut handles = Vec::new();

    for _ in 0..4 {
        let handle = thread::spawn(move || {
            for _ in 0..1000 {
                counter += 1;
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("counter = {}", counter);
}
