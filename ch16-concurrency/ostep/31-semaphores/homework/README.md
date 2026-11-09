# OSTEP 31장 Homework (Code) — semaphore 퍼즐

> 이 레포가 참고한 PDF(v0.91)의 31장에는 Homework 절이 없다. 최신판(threads-sema.pdf)에는 뼈대 C 파일을 semaphore로 완성하는 과제가 있다. 아래 파일 이름·질문은 기억에 근거한 요지이므로 **레포와 최신 PDF에서 확인**할 것.
>
> 주의: 이 C 코드들은 `sem_init`을 쓰므로 **macOS에서는 실행 중 실패한다**(`examples/c/sem_init_macos.c`로 확인함). Linux에서 하거나, 아래 Rust 확장 과제로 대신한다.

## 준비

```sh
git clone https://github.com/remzi-arpacidusseau/ostep-homework
cd ostep-homework/threads-sema    # 폴더 이름은 레포에서 확인
ls *.c                             # fork-join.c, rendezvous.c, barrier.c, reader-writer.c, reader-writer-nostarve.c, mutex-nostarve.c 등
```

## 질문 요지

1. **fork-join**: 부모가 자식을 기다리게 하라(자식에 sleep을 넣어 확인).
2. **rendezvous**: 두 스레드가 코드의 한 지점에서 서로를 기다렸다가 함께 진행하게 하라. semaphore 두 개로.
3. **barrier**: N개 스레드가 모두 도착할 때까지 아무도 지나가지 못하게 하라(일반 해법, 재사용 가능 여부는 레포 설명 참고).
4. **reader-writer**: 기본 reader-writer lock을 만들고 starvation 문제는 일단 무시. sleep으로 다양한 interleaving을 시험.
5. **reader-writer-nostarve**: writer가 굶지 않게 하라.
6. **mutex-nostarve**: semaphore만으로 starvation 없는 mutex(대기 중인 스레드가 결국 반드시 들어가는)를 만들어라.
7. 더 하고 싶다면 Allen Downey의 "The Little Book of Semaphores"(무료).

## Rust 확장 과제

`examples/semaphore`의 `Semaphore`를 복사해 1~5번을 Rust로 푼다. 그다음 같은 문제를 **semaphore 없이** Rust std 도구로 다시 풀어 비교한다.
- fork-join → `JoinHandle::join` 또는 `mpsc` 채널
- rendezvous / barrier → `std::sync::Barrier`
- reader-writer → `std::sync::RwLock<T>` (OS 구현마다 reader/writer 우선순위 정책이 다르다는 문서 문구를 찾아 읽어 볼 것)
