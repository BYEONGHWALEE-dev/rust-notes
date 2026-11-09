# 문제 q01 — 유형: C 대응(분류) | 난이도: ★★☆ | OSTEP 32.1~32.3

각 코드 조각의 버그를 (a) data race, (b) atomicity violation, (c) order violation, (d) deadlock, (e) 버그 없음 중에서 고르고, 같은 의도를 **safe Rust**로 쓰면 rustc가 컴파일을 거부하는지(O/X) 표시하라.

```c
// 1. 공유 포인터를 검사 후 사용 (두 스레드)
T1: if (thd->proc_info) { fputs(thd->proc_info, ...); }
T2: thd->proc_info = NULL;
```

```c
// 2. 생성된 스레드가 main의 초기화를 가정
main: mThread = PR_CreateThread(mMain, ...);   // 생성
mMain: mState = mThread->State;                 // mThread가 아직 대입 전일 수 있다
```

```c
// 3. 전역 int에 두 스레드가 락 없이 ++
counter++;
```

```c
// 4. 두 락을 반대 순서로
T1: lock(L1); lock(L2);      T2: lock(L2); lock(L1);
```

```c
// 5. 락으로 보호하지만 "잔액 확인"과 "출금"을 다른 critical section에서
lock(m); ok = (balance >= amt); unlock(m);
if (ok) { lock(m); balance -= amt; unlock(m); }
```

```c
// 6. 같은 스레드가 non-recursive mutex를 두 번 lock
lock(m); helper(); unlock(m);     // helper()도 lock(m)
```

| 번호 | 분류 | safe Rust에서 컴파일 거부? | 한 줄 이유 |
|---|---|---|---|
| 1 | | | |
| 2 | | | |
| 3 | | | |
| 4 | | | |
| 5 | | | |
| 6 | | | |

마지막으로 OSTEP 그림 32.1(Lu 등의 연구)에서 non-deadlock 버그 중 atomicity·order violation이 차지하는 비율이 대략 얼마였는지 본문에서 찾아 적어라.
