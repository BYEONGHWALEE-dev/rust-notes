# 30장 Homework 풀이 (요지)

> 검증: 미실행(레포 clone·실행 금지 조건). 프로그램이 질문 요지대로라고 가정한 예상이다. **실제 출력으로 확인할 것.**

1. 락 하나, CV 두 개(empty/fill), while 재검사, MAX칸 원형 버퍼(fill_ptr/use_ptr/num_full).
2. 버퍼 1칸이면 producer와 consumer가 번갈아(핑퐁) 진행. 버퍼가 크면 producer가 여러 개를 앞서 채워 `num_full`이 버퍼 크기 근처까지 올라갔다가 consumer가 따라잡는 모양이 된다(스케줄에 따라 다름).
3. 다르다. 코어가 여럿이면 producer·consumer가 진짜 병렬로 돌아 interleaving이 달라진다. 정답 버전이면 **결과(소비된 값 집합)** 는 같고 순서·타이밍만 다르다.
4. sleep이 들어간 지점 × 횟수를 더해 계산한다. consumer가 여럿이면 consumer 쪽 sleep은 병렬로 겹쳐 총시간이 줄 수 있고, 버퍼가 커지면 producer가 consumer를 기다리는 시간이 줄어든다. 정확한 값은 -t로 확인.
5. producer 1, consumer 1이면 CV 하나여도 깨울 상대가 항상 맞으므로 문제없다. consumer 2 이상이면 q04 시나리오(consumer가 consumer를 깨움)를 sleep 문자열로 만들어 **모두 잠드는** 것을 볼 수 있다.
6. q01 시나리오: consumer A가 깨워진 뒤 실행되기 전에 consumer B가 값을 가져가도록 A의 "wait 복귀 직후"에 sleep을 넣는다 → 빈 버퍼에서 get(assert 실패 또는 잘못된 값).
7. 락을 놓은 채 put/get을 하면 두 consumer가 같은 `use_ptr`를 읽거나 `num_full`을 동시에 바꾸는 **data race** → 같은 값을 두 번 소비하거나 값을 잃는다. (Rust에서는 버퍼가 Mutex 안에 있어 이런 코드는 컴파일되지 않는다.)
