# PR #10334 Native Skia 체크아웃에서 검토용 PNG 제외

[PR #10334](https://github.com/edwardkim/rhwp/pull/10334)의 head `3992eb8389f8962ef27438f024fa99e862d5af76`를 작업지시자 승인에 따라 [작성자가 직접 검토](https://github.com/edwardkim/rhwp/pull/10334#pullrequestreview-6334139878)했다. 검토 요청이나 보류 의견은 없었다. [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/49316928508)와 [최종 정책 검사](https://github.com/edwardkim/rhwp/actions/runs/49323238620) 통과 후 일반 권한으로 [devel에 병합](https://github.com/edwardkim/rhwp/commit/1809440b9f9debeede1cf9ed821e0b0c8ce85004)했다. 병합 SHA는 `1809440b9f9debeede1cf9ed821e0b0c8ce85004`이고 트리 `0a0e56157cc7`는 시뮬레이션과 일치했다. 제품 코드와 조판은 변경하지 않았다.

Native Skia의 단일 체크아웃에서 `mydocs/pr/assets/**/*.png`만 제외했다. 워크플로 검사에서 제외 범위가 바뀌거나 체크아웃이 늘면 실패한다. 해당 경로의 PNG를 입력으로 추가할 때 패턴을 다시 검토해야 한다. 캐시 저장 조건과 필수 집계는 유지했다.

[네 조건의 비교 실험](https://github.com/postmelee/rhwp/actions/runs/49301410085)에서 연 경로 5,503개와 읽은 경로 5,501개의 해시가 같았다. 제외 대상 39,017개 중 연 파일은 없었다. [실제 Native 검사](https://github.com/edwardkim/rhwp/actions/runs/49316928508/job/151749689180)에서도 테스트 278개의 ID와 판정이 일치했고 누락·중복이 없었다. 체크아웃은 108초였다. 같은 기준의 #10336에서는 243초였다. 두 실행 모두 캐시가 없었다. 병렬 작업이므로 전체 대기 시간의 감소 폭은 이 차이와 다르다.

로컬에서 Python 360개, Node 229개, 실행 시간 및 재사용 검사 380개와 actionlint를 통과했다.

[실행 시간 자료 게시](https://github.com/edwardkim/rhwp/actions/runs/49327668373/job/151787860878)에서 병합 SHA 일치와 `published=true`를 확인했다. [자료 커밋](https://github.com/edwardkim/rhwp/commit/25339b07d25cd6aae546eb94ab2137b530217658)은 `25339b07d25cd6aae546eb94ab2137b530217658`이다. [부모 이슈 #9911](https://github.com/edwardkim/rhwp/issues/9911)은 운영 관측을 위해 유지한다.
