// 과제 05 — unwrap 호출을 견고한 에러 처리로 바꾸기 (20.3 정리 직전의 개선 아이디어)
//
// 시작 코드: examples/no-listing-07-final-code 의 src/, hello.html, 404.html 을 이 디렉토리에 복사한다.
//
// 요구사항:
// - lib.rs와 main.rs의 unwrap 호출을 하나씩 찾아 "실패하면 어떤 상황인가"를 적는다.
// - 호출자에게 돌려줄 수 있는 곳은 Result로 바꾼다(예: execute, handle_connection).
// - Drop처럼 Result를 돌려줄 수 없는 곳은 어떻게 처리할지 정한다.
// - 잘못된 요청 하나 때문에 서버 전체나 워커 스레드가 죽지 않게 한다.
