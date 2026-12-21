# #10498 쪽 경계로 나뉜 문단의 인라인 수식 소유 쪽

제보자의 재현 스크립트를 기준 CLI와 저장소 `samples/text-align-2.hwp`에 실행했다. 결과는 3쪽이다. 기준판의 장문은 문단 번호 41로 만들어졌고, 2쪽의 `PartialParagraph`는 줄 0..11, 3쪽의 `PartialParagraph`는 줄 11..12이다. 9개 수식 `Shape`가 모두 3쪽에 등록돼 제보와 같은 소유 쪽 오류를 재현했다.

`pagination.rs`의 인라인 개체 쪽 라우팅과 `typeset/section/controls.rs`의 조판 단계가 수식을 같은 인라인 소유 계약으로 처리하는지 확인한다. 일반 문단·그림·도형, 저장 줄 및 합성 줄의 기존 동작을 보존하면서 실제 앵커 줄 소유 쪽을 공통으로 사용해야 한다. 재현 입력의 한컴 2024 인쇄 요청은 진행 중이다.

기준: `upstream/devel` `2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60`. 현재 검증 브랜치 `review/integration-20261222-batch15`의 원 PR 적용 head는 `ab98d865872e2602cbb58fa0212fe36231a43fbb`이다.
