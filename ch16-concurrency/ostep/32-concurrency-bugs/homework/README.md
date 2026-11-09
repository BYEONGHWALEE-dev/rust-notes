# OSTEP 32장 Homework (Code) — vector-*.c로 deadlock 다루기

> 이 레포가 참고한 PDF(v0.91)의 32장에는 Homework 절이 없다. 최신판(threads-bugs.pdf)에는 "벡터 두 개를 더하는" 작은 C 프로그램 여러 버전으로 deadlock과 해법을 비교하는 과제가 있다. 아래 파일 이름·옵션·질문은 기억에 근거한 요지이므로 **레포 README와 최신 PDF에서 확인**할 것.

## 준비

```sh
git clone https://github.com/remzi-arpacidusseau/ostep-homework
cd ostep-homework/threads-bugs    # 폴더 이름은 레포에서 확인
cat README.md
ls vector-*.c                      # vector-deadlock.c, vector-global-order.c, vector-try-wait.c, vector-avoid-hold-and-wait.c, vector-nolock.c 등
make
```

- 옵션(레포에서 확인): `-n` 스레드 수, `-l` 반복 수, `-v` 상세, `-t` 시간 측정, `-d` deadlock이 나기 쉬운 모드(스레드마다 벡터 순서를 바꿈), `-p` 스레드마다 서로 다른 벡터를 써서 병렬로.
- pthread mutex만 쓰므로 macOS에서 빌드될 가능성이 높다(미확인).

## 질문 요지

1. `vector-deadlock.c`와 공통 코드(main-common.c 등)를 읽고, `-n 2 -l 1 -v`의 출력이 실행마다 바뀌는지 보라.
2. `-d`를 주고 반복 수를 늘려라. 코드가 항상 deadlock하나? 
3. 스레드 수를 바꾸면? 스레드가 하나면 deadlock이 날 수 있나?
4. `vector-global-order.c`: 어떻게 deadlock을 피하나? 두 벡터가 **같은** 경우를 왜 특별히 처리하나?
5. `-t -n 2 -l 100000 -d`로 시간을 재라. 반복 수·스레드 수를 늘리면?
6. `-p`(병렬 모드)를 켜면 시간이 어떻게 바뀌나?
7. `vector-try-wait.c`: 첫 trylock은 꼭 필요한가? 재시도 횟수는 스레드 수에 따라 어떻게 늘어나나? 속도는 global-order와 비교해 어떤가?
8. `vector-avoid-hold-and-wait.c`: 전역 락 방식의 문제는? `-p`일 때와 아닐 때 성능은?
9. `vector-nolock.c`: fetch-and-add로 락 없이 한다. 의미가 다른 버전과 정확히 같은가? 왜?
10. nolock 버전의 성능을 다른 버전과 비교하라(`-p` 유무 모두).

## Rust 확장 과제

`struct Vector { values: Mutex<Vec<i64>> }`와 `fn add(dst: &Vector, src: &Vector)`를 만들어 위 버전들을 Rust로 옮긴다.
- deadlock 버전: `dst` 락 → `src` 락. 컴파일되고 멈추는 것을 확인.
- global-order 버전: `std::ptr::eq`로 같은 벡터를 거르고 주소 순서로 잠금(q04 3번).
- try-wait 버전: `try_lock` + 재시도 횟수 카운트.
- nolock 버전: `Vec<AtomicI64>` + `fetch_add`. "두 벡터 덧셈이 하나의 원자적 단위"라는 의미가 사라지는 것을 9번 답과 연결해 설명.
