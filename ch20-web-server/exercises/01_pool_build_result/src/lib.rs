// 과제 01 — ThreadPool::build로 Result 반환하기 (20.2 new에서 스레드 개수 검증하기)
//
// 시작 코드: examples/listing-20-13 의 src/, hello.html, 404.html 을 이 디렉토리에 복사한다.
//            (최종 버전에서 하고 싶으면 examples/no-listing-07-final-code 를 복사해도 된다.)
//
// 요구사항:
// - 다음 시그니처의 함수를 작성한다:
//       pub fn build(size: usize) -> Result<ThreadPool, PoolCreationError>
// - size가 0이면 panic 대신 Err(PoolCreationError)를 반환한다.
// - PoolCreationError 타입을 직접 정의한다(Debug, Display 구현 권장).
// - main.rs에서 build를 쓰도록 바꾸고, 12장 Config::build처럼 에러를 처리한다.
// - new(assert!)와 build(Result) 중 어느 쪽이 이 상황에 맞는지 notes/에 적는다.
