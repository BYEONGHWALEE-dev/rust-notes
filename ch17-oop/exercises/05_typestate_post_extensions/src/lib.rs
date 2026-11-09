// 과제 05 — 타입 상태 버전에 같은 요구사항 적용하기 (17.3 다른 타입으로 변환하는 것으로 전환 구현하기)
//
// 시작 코드: examples/listing-17-21/src/lib.rs 와 src/main.rs 를 이 디렉토리의 src/에 복사한다.
//
// 요구사항: 과제 01~03의 요구사항을 이 디자인에 적용한다.
// - reject: PendingReviewPost를 DraftPost로 되돌린다.
// - approve 두 번: 두 번째 approve 전까지는 Post(게시물)를 얻을 수 없다.
// - Draft에서만 텍스트 추가: 이 디자인에서 이미 만족하는지 확인한다.
// - 잘못된 사용(예: 승인 한 번 후 content 호출)이 컴파일 에러가 되는지 main.rs에서 시험해 본다.
