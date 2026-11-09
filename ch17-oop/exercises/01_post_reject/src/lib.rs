// 과제 01 — reject 메서드 추가하기 (17.3 상태 패턴의 장단점)
//
// 시작 코드: examples/listing-17-18/src/lib.rs 와 src/main.rs 를 이 디렉토리의 src/에 복사한다.
//            (Cargo.toml의 package 이름은 main.rs의 `use blog::Post`에 맞춰 blog로 두었다.)
//
// 요구사항:
// - 게시물의 상태를 PendingReview에서 Draft로 되돌리는 `reject` 메서드를 Post에 추가한다.
// - Draft나 Published 상태에서 reject를 호출하면 아무 일도 일어나지 않는다.
// - main.rs에 reject 후 content()가 빈 문자열이고, 다시 request_review → approve 하면
//   내용이 보이는 흐름을 assert_eq!로 확인한다.
