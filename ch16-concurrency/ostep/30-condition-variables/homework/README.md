# OSTEP 30장 Homework (Code) — producer/consumer 변형 돌려 보기

> 이 레포가 참고한 PDF(v0.91)의 30장에는 Homework 절이 없다. 최신판(threads-cv.pdf)에는 ostep-homework 레포의 producer/consumer C 프로그램들을 옵션을 바꿔 가며 돌리는 과제가 있다. 아래 파일 이름·옵션·질문은 기억에 근거한 요지이므로 **레포 README와 최신 PDF에서 확인**할 것.

## 준비

```sh
git clone https://github.com/remzi-arpacidusseau/ostep-homework
cd ostep-homework/threads-cv      # 폴더 이름은 레포에서 확인
cat README.md
ls main-*.c                        # main-two-cvs-while.c, main-two-cvs-if.c, main-one-cv-while.c, main-two-cvs-while-extra-unlock.c 등
make
```

- 공통 옵션(레포에서 확인): `-l` 생산 개수, `-m` 버퍼 크기, `-p` producer 수, `-c` consumer 수, `-P`/`-C` producer·consumer의 지점별 sleep 문자열(interleaving 강제), `-v` 상세 출력, `-t` 시간 측정.
- 이 코드는 sem이 아니라 pthread mutex/cond만 쓰므로 macOS에서도 빌드될 가능성이 높다(미확인). 안 되면 Linux에서.

## 질문 요지

1. `main-two-cvs-while.c`(정답 버전)를 읽고 이해하라.
2. producer 1, consumer 1로 돌리고 버퍼 크기(`-m`)를 바꿔 보라. 동작은 어떻게 바뀌나? 버퍼 크기가 클 때 `num_full`은 어떻게 변할 것 같은가?
3. 머신(코어 수)에 따라 결과가 달라질까?
4. sleep 문자열을 줘서 producer 1, consumer 여럿으로 돌릴 때 걸리는 시간을 예측하라(`-t`). 버퍼 크기를 바꾸면?
5. `main-one-cv-while.c`: 특정 sleep 문자열로 문제(모두 잠들기)를 일으킬 수 있나? (producer 1, consumer 1이면? consumer 2면?)
6. `main-two-cvs-if.c`: consumer 2 이상일 때 문제를 일으키는 sleep 문자열을 찾아라.
7. `main-two-cvs-while-extra-unlock.c`: get/put 주변에서 락을 일찍 놓는다. 어떤 문제가 생기나? 예를 만들어라.

## Rust 확장 과제

`examples/bounded-buffer`를 옵션으로 변형해 같은 실험을 Rust로 한다.
- `--one-cv`: not_full/not_empty를 하나의 Condvar로 합치고 `notify_one` → 언젠가 멈추는지(q04) 관찰. `thread::sleep`을 지점별로 넣어 interleaving을 강제해 보라.
- `--if`: `wait_while` 대신 `if` + `wait` → q02처럼 panic하는지.
- 버퍼 크기별 시간 측정(`Instant`).
