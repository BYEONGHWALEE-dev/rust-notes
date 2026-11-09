# OSTEP 27장 Homework (Code) — helgrind로 스레드 버그 찾기

> 이 레포가 참고한 PDF(v0.91)의 27장에는 Homework 절이 없다. **최신판**(공식 사이트의 threads-api.pdf)에는 `valgrind --tool=helgrind`로 작은 C 프로그램의 버그를 찾는 과제가 있다. 아래 파일 이름과 질문은 최신판 기억에 근거한 요지이므로 **레포·최신 PDF에서 확인**할 것.

## 준비

```sh
git clone https://github.com/remzi-arpacidusseau/ostep-homework
cd ostep-homework/threads-api      # 폴더 이름은 레포에서 확인
ls *.c                              # main-race.c, main-deadlock.c, main-deadlock-global.c, main-signal.c, main-signal-cv.c 등
```

- helgrind(valgrind)는 **현재 macOS에서 쓸 수 없다**(이 Mac에도 없음). Linux에서 실행한다:
  ```sh
  gcc -g -o main-race main-race.c -pthread
  valgrind --tool=helgrind ./main-race
  ```
- macOS 대안: clang ThreadSanitizer. 이 Mac에서 `26-threads-intro/examples/c/race_counter.c`로 확인한 결과 **data race는 잡았다**. 반면 락 순서가 뒤집힌(lock-order inversion) 작은 프로그램은 `TSAN_OPTIONS=detect_deadlocks=1`을 줘도 **보고하지 않았다**(실행함, macOS). 그러므로 deadlock 문항(3~5)은 Linux helgrind로 하는 게 좋다.
  ```sh
  cc -g -fsanitize=thread -o main-race main-race.c && ./main-race
  ```

## 질문 요지

1. `main-race.c`: 코드를 읽고 버그를 예상한 뒤 helgrind를 돌려라. 문제의 코드 줄을 정확히 짚는가? 어떤 정보를 주는가?
2. 문제 줄 하나를 지우면? 한쪽 갱신에만 락을 걸면? 양쪽 모두 걸면? 각 경우 helgrind 보고는?
3. `main-deadlock.c`: 어떤 문제가 생길 수 있나? (락 두 개를 스레드마다 반대 순서로)
4. 그 코드에 helgrind를 돌리면 무엇을 보고하나?
5. `main-deadlock-global.c`: 같은 문제가 있나? helgrind 보고는 같은가? helgrind 같은 도구의 한계는?
6. `main-signal.c`: 부모가 자식을 플래그 spin으로 기다린다. 왜 비효율적인가(특히 자식이 오래 걸리면)?
7. 그 코드에 helgrind를 돌리면? 코드가 실제로 정확한가?
8. `main-signal-cv.c`: CV로 바꾼 버전은 왜 더 나은가? 정확성과 성능 양쪽에서.
9. `main-signal-cv.c`에 helgrind를 돌리면 에러를 보고하나?

## Rust 확장 과제

각 C 파일을 Rust로 옮겨 본다. 예상: main-race → 컴파일 에러(26장 q02), main-deadlock → **컴파일되고 실행 중 멈춤**(32장), main-signal(플래그 spin) → `AtomicBool`로만 컴파일됨(그냥 bool 공유는 거부), main-signal-cv → `Mutex<bool>` + `Condvar`. 어떤 것이 컴파일 단계에서 막히고 어떤 것이 안 막히는지 표로 정리하라.
