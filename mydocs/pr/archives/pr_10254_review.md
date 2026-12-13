# PR #10254 검토

## 현재 판정

**승인 — 캐시 정책의 검토 및 로컬 계약 검사 완료.** [통합 PR #10267](https://github.com/edwardkim/rhwp/pull/10267)의 동일 head에서 CI를 확인하고 병합했습니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10254](https://github.com/edwardkim/rhwp/pull/10254) · postmelee |
| 원 head | `8da1b193b58e91d235cf669c125606889df51f57` |
| 고정 devel | `4782f3f6ab976071f88e4d034ac9a30566ad713e` |
| 체리픽 | `957aeff43501e37769789c961d8e41cf291d63e5` |
| 관련 이슈 | [#9911](https://github.com/edwardkim/rhwp/issues/9911) 참조 |

## 검토 범위와 결과

- 여섯 fuzz 대상은 하나의 Rust 의존성 캐시 키를 공유합니다. 키에 러너 이미지 식별자를 유지하고 `parse_hwp` 작업에만 업로드를 허용해 동시 쓰기를 줄입니다.
- 캐시 세대 정리는 fuzz 키 오른쪽의 환경 해시와 의존성 해시를 같은 그룹으로 묶습니다. 기존 타깃별 그룹과 공유 그룹은 별개로 유지합니다.
- 변경 범위는 GitHub Actions의 Rust 의존성 캐시입니다. 조판·렌더링 증적의 적용 대상이 없습니다.

분리한 코드 후보는 `8ac6cfff39bf114c72cce6ee3a12e4be1b27d73e`입니다. 기준 `4782f3f6ab976071f88e4d034ac9a30566ad713e` 대비 변경 파일 5개와 원 PR의 체리픽 출처를 확인했습니다. 워크플로 구문과 캐시·릴리스 채널 정책 테스트 50건이 통과했습니다.

## 원격 검증 및 병합

- 코드 head `8ac6cfff39bf114c72cce6ee3a12e4be1b27d73e`에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/49095406420), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/49095406358), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/49095406311), [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/49095406404)의 결과를 확인했습니다.
- 2026-12-13 19:28 KST 일반 병합으로 [`6017375164`](https://github.com/edwardkim/rhwp/commit/6017375164625049ab9e4b37d510bc8031c01137)에 반영했습니다. 워크플로 변경이므로 옵션 2의 별도 기록 PR에 이 문서를 두었습니다.
- [이슈 #9911](https://github.com/edwardkim/rhwp/issues/9911)은 참조입니다. 캐시 변경 범위만 확인했으며 이슈를 열어 둡니다.
- [nextest 실행 시간 자료 갱신](https://github.com/edwardkim/rhwp/actions/runs/49098428544)에서 병합 SHA `6017375164625049ab9e4b37d510bc8031c01137`의 게시를 확인했습니다. [게시 커밋 `94a31e5cb9`](https://github.com/edwardkim/rhwp/commit/94a31e5cb92578468e24af96e1c3b15252a54df0).

## Merge 후 contributor PR comment 계획

원 head `8da1b193b58e91d235cf669c125606889df51f57`의 여섯 fuzz 대상 캐시 공유 및 세대 정리를 [통합 PR #10267](https://github.com/edwardkim/rhwp/pull/10267)로 반영한 사실과, 확인한 로컬 계약 검사 50건 및 [코드 CI](https://github.com/edwardkim/rhwp/actions/runs/49095406420)를 안내합니다. 원 PR에는 개별 검토 기록과 병합 커밋을 연결합니다. 변경 범위는 GitHub Actions의 캐시 정책이며 시각 자료의 적용 범위에 해당하지 않습니다. 리뷰 요청이 해소된 것을 조회한 뒤 원 PR을 닫습니다.
