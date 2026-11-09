# 문제 q04 — 유형: 계산(추적) | 난이도: ★★★ | OSTEP 30.2 Single CV And While (그림 30.8~30.9) / 30.3 Covering Conditions

q01 코드에서 `if`를 `while`로 바꿨다. CV는 **여전히 하나**다. 칸 1개 버퍼, consumer 2개(Tc1, Tc2), producer 1개(Tp).

## 질문

1. 아래 순서를 이어서 세 스레드가 **모두 잠드는** 상황을 완성하라.
   - Tc1: 버퍼가 비어 잠든다.
   - Tc2: 버퍼가 비어 잠든다.
   - Tp: 값을 넣고 signal(→ Tc1 깨움), 다시 루프를 돌아 버퍼가 차 있어 잠든다.
   - Tc1: 깨어나 값을 가져가고 signal …
2. 왜 이런 일이 생기나? "signal은 누구를 깨우는가"의 관점에서 설명하라.
3. 해결책 두 가지를 적어라: (a) OSTEP 그림 30.10의 방법, (b) 30.3 covering condition의 방법. 각각의 비용은?
4. `examples/bounded-buffer`는 (a)와 (b) 중 무엇을 썼나?
