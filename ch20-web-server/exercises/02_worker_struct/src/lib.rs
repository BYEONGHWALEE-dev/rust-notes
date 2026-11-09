// 과제 02 — Worker 구조체 직접 구현하기 (20.2 ThreadPool에서 스레드로 코드의 전송을 담당하는 Worker 구조체)
//
// 시작 코드: examples/listing-20-14 의 src/, hello.html, 404.html 을 이 디렉토리에 복사한다.
//            examples/listing-20-15 는 답이므로 먼저 보지 않는다.
//
// 요구사항(책의 네 단계):
// 1. id와 JoinHandle<()>를 가지고 있는 Worker 구조체를 정의한다.
// 2. ThreadPool이 Worker 인스턴스의 벡터를 갖도록 변경한다.
// 3. id 숫자를 받아서 id와 빈 클로저로 생성된 스레드를 가진 Worker 인스턴스를
//    반환하는 Worker::new 함수를 정의한다.
// 4. ThreadPool::new에서 for 루프 카운터로 id를 만들고, 그 id로 새 Worker를 만들어 벡터에 저장한다.
// - Worker는 외부에 공개할 필요가 없다(pub 여부를 생각해 본다).
