// 과제 03 — Draft 상태에서만 텍스트 추가 허용하기 (17.3 상태 패턴의 장단점)
//
// 시작 코드: examples/listing-17-18/src/lib.rs 와 src/main.rs 를 이 디렉토리의 src/에 복사한다.
//
// 요구사항:
// - 게시물이 Draft 상태일 때만 add_text가 내용을 바꾼다. 다른 상태에서는 무시한다.
// - 책의 힌트: 상태 객체가 콘텐츠에 관한 변경은 담당하지만 Post를 수정할 책임은 없도록 한다.
// - main.rs에서 request_review 이후 add_text가 무시되는지 assert_eq!로 확인한다.
