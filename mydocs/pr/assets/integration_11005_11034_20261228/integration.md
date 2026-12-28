# 원 PR을 합칠 때 생긴 두 가지 차이

## Studio의 의존성 충돌

#11028과 #11031은 각각 Anthropic SDK와 @noble/hashes를 올린다. 두 의존성이 package.json과 package-lock.json에서 이웃한 줄에 있어 한쪽 파일을 그대로 선택하면 다른 변경이 사라진다. 공통 조상에서 두 PR이 바꾼 JSON 키를 대조해 각 변경을 모두 보존했다. 적용 순서를 바꾼 결과와도 JSON 객체가 같다. 두 파일은 #11031 체리픽에 함께 반영했다.

통합한 잠금 파일로 별도 디렉터리에서 npm ci를 실행했다. Studio는 SDK 1.25.0과 hashes 2.5.1을, Studio와 Chrome 확장은 각각 Vite 8.4.6을 설치했고 두 빌드 모두 통과했다. 워크플로 변경은 같은 액션의 고정 커밋을 갱신한 40곳이다. rust-cache 8곳, install-action 1곳, upload-artifact 30곳, action-gh-release 1곳으로 구분했다. 실행 조건과 권한은 유지된다.

## 시각 증적의 줄 끝

`9e96b23e11..4b695271dc`를 git diff --check로 검사하니 #11017의 issue_10984와 issue_10999에 포함된 TSV 25개에서 CRLF가 줄 끝 공백으로 검출됐다. 중간 대조본을 포함해 이 파일들의 줄 끝만 LF로 통일하고, 원본과 각 행의 바이트가 같은지 확인한다. 판정 수치와 이미지, 렌더링 코드에는 손대지 않는다.
