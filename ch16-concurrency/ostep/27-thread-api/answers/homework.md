# 27장 Homework 풀이 (요지)

> 검증: 미실행. helgrind는 macOS에서 실행할 수 없고 ostep-homework 레포를 clone하지 않았다. 아래는 각 파일이 질문 요지대로의 코드라는 **가정**하의 예상이다. Linux에서 helgrind로 확인할 것.

1. 두 스레드(또는 main과 자식)가 공유 변수 `balance`류를 락 없이 갱신 → helgrind는 "Possible data race during write of size 4 at ..."와 함께 **두 접근의 스택(파일:줄)** 을 보여 준다. 줄 번호까지 정확히 짚는다.
2. 한쪽 갱신만 지우면 공유 접근이 하나뿐이라 race 보고 없음. 한쪽만 락을 걸면 여전히 race(다른 쪽이 락 없이 접근). 양쪽 모두 **같은 락**을 걸면 보고 없음.
3. 스레드 A는 m1→m2, 스레드 B는 m2→m1 순서로 잡으면 둘 다 첫 락을 쥐고 상대를 기다리는 **deadlock**이 가능하다(타이밍에 따라 안 날 수도 있다).
4. helgrind는 "lock order violated"(락 획득 순서 그래프의 cycle)를 보고한다. 실제로 멈추지 않은 실행에서도 **잠재적** deadlock을 알려 준다.
5. 전역 락 g로 m1·m2 획득 전체를 감싸면 cycle이 있어도 동시에 진입할 수 없어 deadlock이 **나지 않는다.** 그런데도 helgrind는 같은 lock-order 경고를 낼 수 있다 → 도구는 보수적이라 false positive가 있다. 결과를 맹신하지 말고 이유를 따져야 한다.
6. 부모가 `while (done == 0) ;`으로 돈다 → 자식이 끝날 때까지 CPU 한 개를 통째로 낭비. 단일 CPU면 자식의 실행 시간까지 빼앗는다.
7. 플래그를 락 없이 읽고 쓰므로 helgrind는 race를 보고한다. x86에서는 "대체로 동작"하지만 C 표준상 data race(UB)이고, 컴파일러 최적화로 무한 루프가 될 수도 있다(volatile/atomic 아님).
8. CV 버전은 부모가 **잠들어** 기다리므로 CPU를 쓰지 않고(성능), 락 안에서 조건을 `while`로 검사하므로 race도 없다(정확성).
9. 보고 없음(올바른 동기화).
