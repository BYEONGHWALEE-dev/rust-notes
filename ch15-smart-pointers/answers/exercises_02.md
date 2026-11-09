# 과제 02 모범 답안 — 순환 참조를 출력해 보기

> 검증: 미실행 (Rust 미설치 상태에서 작성. `cd exercises/02_cycle_stack_overflow && cargo run; echo "exit=$?"`로 확인할 것)

## TODO 1: 주석을 해제하기 전

책 출력과 같다.

```
a initial rc count = 1
a next item = Some(RefCell { value: Nil })
a rc count after b creation = 2
b initial rc count = 1
b next item = Some(RefCell { value: Cons(5, RefCell { value: Nil }) })
b rc count after changing a = 2
a rc count after changing a = 2
```

정상 종료(exit 0)된다. 하지만 `a`와 `b`의 힙 메모리는 해제되지 않는다. `main` 끝에서 `b`가 버려지면 카운트가 2에서 1로, 이어서 `a`가 버려지면 2에서 1로 줄 뿐 0이 되지 않는다. 다만 프로세스가 곧바로 끝나서 OS가 메모리를 회수하므로 겉으로는 드러나지 않는다.

## TODO 2: 주석을 해제한 뒤

위 7줄 다음에 아래 패턴이 끝없이 중첩되며 출력되다가 비정상 종료한다.

```
a next item = Some(RefCell { value: Cons(10, RefCell { value: Cons(5, RefCell { value: Cons(10, ...
```

마지막에 stderr로 다음이 찍힌다.

```
thread 'main' has overflowed its stack
fatal runtime error: stack overflow
```

- 프로세스는 abort(SIGABRT)로 끝난다. macOS 셸에서는 `Abort trap: 6`이 보이고 exit 상태는 보통 134다.
- `panic!`이 아니라 abort이므로 exit 코드 101도, 백트레이스 안내도 없다.
- stdout은 버퍼링된다. 그래서 abort 직전에 버퍼에 남아 있던 마지막 조각은 화면에 안 나올 수 있다.

## 해설

- `#[derive(Debug)]`가 만든 `List`의 `fmt`는 `Cons(i32, RefCell<Rc<List>>)`의 각 필드를 재귀적으로 출력한다. `RefCell`의 Debug는 안의 `Rc<List>`를, `Rc`의 Debug는 가리키는 `List`를 출력한다.
- `a → b → a → ...`로 순환하므로 재귀가 끝나지 않고, 함수 호출마다 스택 프레임이 쌓이다가 스택을 넘친다.
- 같은 순환이 메모리 누수의 원인이기도 하다. Rust의 소유권 검사는 `Rc` + `RefCell` 조합으로 만든 순환을 막지 않는다. 해결책은 한쪽 방향을 `Weak<T>`로 만드는 것이다(예제 15-28, `problems/q07` 참고).
