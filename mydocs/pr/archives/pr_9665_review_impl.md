# PR #9665 적용 기록 · Dependabot 갱신 18건

[통합 검토](pr_9665_review.md)의 기준 브랜치는 `review/integration-20261130-dependabot`이었다. 최신 `upstream/devel`의 `0a9750ae810a9c552e20759e5cbb774016ad4b33`에서 출발해 아래 순서로 원본 커밋을 적용했다. 원본 저장소는 `edwardkim/rhwp`다. 최종 제출 커밋은 `3576ce53ce0b3573d6031cf3465f8ceff4dbf7a7`이다.

| 순서 | 원본 PR | 원본 head SHA | 적용 SHA | 적용 기록 |
| ---: | --- | --- | --- | --- |
| 1 | [#9636](https://github.com/edwardkim/rhwp/pull/9636) | `01541bc4f898fb9a1c437d277b009d772933deeb` | `dec1d7f9da8c9a5726e23599e0f6a6a6c1209c83` | 체리픽 |
| 2 | [#9637](https://github.com/edwardkim/rhwp/pull/9637) | `87e82592594c5e27d775466b620eca9b35d3b715` | `e081bd7f34d99f69bb1f52752a91d0c7e84e31ab` | 체리픽 |
| 3 | [#9638](https://github.com/edwardkim/rhwp/pull/9638) | `c113ed38c69efdf5ca9a774f8759eba61f43fb01` | `7e7891878dc2569363226d4019c62b0aa6791146` | 체리픽 |
| 4 | [#9639](https://github.com/edwardkim/rhwp/pull/9639) | `33f54cc89b6f61a513429c3ee2dc934e069472a2` | `15ecda3854f194b4f0f76c1cd69b4d9002c4f748` | 체리픽 |
| 5 | [#9640](https://github.com/edwardkim/rhwp/pull/9640) | `9615ad536aa70224c06d9e40d52273ffb43d74e2` | `90823bf1bb9831afb170a78ee43395bd83340604` | 체리픽 |
| 6 | [#9641](https://github.com/edwardkim/rhwp/pull/9641) | `d369a30eac80a412b51d79b0280754194a66cfca` | `d08ba87097bdb449bf29c76f7d4dc586a2cfdd17` | 체리픽 |
| 7 | [#9642](https://github.com/edwardkim/rhwp/pull/9642) | `1176998ca0ab4c1d5dc3538340c52ccbc3ff492a` | `e49a2f9891aca14f865c3ee20d4dadea7ccb5be4` | 체리픽 |
| 8 | [#9643](https://github.com/edwardkim/rhwp/pull/9643) | `148e40fc9802cf9e47c8f820dfd395c7ca50f8b8` | `b08e39e9d2e6961d1cbec3e70e45297e54af656f` | 체리픽 |
| 9 | [#9644](https://github.com/edwardkim/rhwp/pull/9644) | `0c5ebeca660fcfd0346b6d0f31274eedcdac5abb` | `8148299bcbc88531f5c46a3e4b6e6f822f5edc89` | Studio manifest 충돌 보정 |
| 10 | [#9645](https://github.com/edwardkim/rhwp/pull/9645) | `02c700b8628565afb4f6e3cbead3ca956817e916` | `42cc3c4567ed49cb6d9d3926a266161e16c8b9c1` | 체리픽 |
| 11 | [#9646](https://github.com/edwardkim/rhwp/pull/9646) | `3ddc8aaaef19c6f3c1a65c21e8b0728f42b918cb` | `96a9e4c19e8ce85cd7ec0786de2ef0a07edb8beb` | 체리픽 |
| 12 | [#9647](https://github.com/edwardkim/rhwp/pull/9647) | `1bf24e2027d6270b35d8e6e6750d0b5dbcc09761` | `98111e30c61dfbeb122549a7da06f307e93a5411` | 체리픽 |
| 13 | [#9648](https://github.com/edwardkim/rhwp/pull/9648) | `e20d2fffbd8be11132f6ab22bd2b13cf5c03a52f` | `106c5d5bed3094f199895bd6dfe95e7d9042f6e0` | 체리픽 |
| 14 | [#9649](https://github.com/edwardkim/rhwp/pull/9649) | `933fd73bb6fd3a76161a67a7b52c0fd5781a5e44` | `24e1a521b4067a5bc5363dfdde9689edbf32ab3c` | 체리픽 |
| 15 | [#9650](https://github.com/edwardkim/rhwp/pull/9650) | `1fc4f545f831edefead7393c1c7b1604301ef5dc` | `d9f6b70a7cc2f90cc8aea75d8a98d6a57ca5651c` | 체리픽 |
| 16 | [#9651](https://github.com/edwardkim/rhwp/pull/9651) | `7bbcbf8277b2c42b7e3c622db2512b7b9452f37f` | `19c0091090c6debc9707f5712c167c480d6f93ec` | 체리픽 |
| 17 | [#9652](https://github.com/edwardkim/rhwp/pull/9652) | `c80dbae296db692e464f3f82565fd5da2f7c0177` | `b3cd4f4d8b63c62e373353943467286c77c77b0e` | 체리픽 |
| 18 | [#9653](https://github.com/edwardkim/rhwp/pull/9653) | `4c771ca652d680b44d902cfaca35c1442d47802c` | `3576ce53ce0b3573d6031cf3465f8ceff4dbf7a7` | 체리픽 |

원본 PR 리뷰어는 `jangster77`로 지정했다. 2026년 11월 30일 15:03 KST에 GitHub API로 각 PR의 리뷰어와 표의 원본 head SHA를 확인했다. #9644의 `package.json` 충돌은 먼저 들어온 `@types/chrome` 0.3.8과 `puppeteer-core` 25.19.0을 함께 유지해 해결했고, 프로젝트별 lockfile과 실제 브라우저 실행으로 확인했다.

GitHub Full CI가 완료된 뒤 통합 PR을 병합했다. 병합 결과와 CI 링크는 통합 검토에 기록했다. Actions 실행 파일을 포함한 통합 PR의 기록은 별도 문서 PR로 반영한다. 기록 반영 뒤 원본 PR의 종료 상태를 확인하고 이 작업에서 만든 브랜치와 임시 자료를 정리한다.
