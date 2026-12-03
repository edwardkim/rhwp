# Native 앱의 본문 도형·수식 속성

Native worker의 `capabilities.editableObjectAt`가 참이면 앱은 열린 문서의 쪽에서 사각형, 타원, 선, 수식을 선택하고 속성을 편집할 수 있다. 화면의 탭 위치는 확대, 스크롤, 장치 배율을 되돌려 쪽의 왼쪽 위 기준 논리 픽셀로 전달한다.

```json
{"op":"editableObjectAt","target":{"documentId":1,"revision":2},"page":0,"x":140.0,"y":120.0}
```

응답에는 `kind: "editableObject"`, 요청의 `target`, `page`, `fontGeneration`과 `object`가 들어온다. `object`가 있으면 `kind`, `address`, 쪽 좌표계의 `bounds`, `editable`, `properties`를 읽는다. 그림이 맨 위에 있으면 `object`는 `null`이고 `pictureAddress`에 주소가 들어온다. 이때 기존 `pictureObject {target,page,address}`로 그 그림의 속성을 조회한다. 지원하지 않는 표나 묶음이 가리고 있거나 빈 곳이면 두 필드 모두 `null`이다. `editableObjectAt` 기능이 없는 버전에서는 기존 `pictureObjectAt`을 사용한다.

| 개체 | 읽을 수 있는 속성 | 변경할 수 있는 속성 |
| --- | --- | --- |
| `shape` | `shapeType` (`rectangle`, `ellipse`, `line`), `width`, `height` | `width`, `height` |
| `equation` | `script`, `fontSize`, `width`, `height` | `script`, `fontSize` |

크기는 HWPUNIT(1인치에 7,200단위), 글자 크기는 1포인트에 100단위다. 변경할 필드만 담는다. 수식의 스크립트나 글자 크기가 바뀌면 코어가 수식 상자의 크기를 다시 계산한다.

```json
{"op":"executeCommand","target":{"documentId":1,"revision":2},"command":{"command":"updateShapeObject","shape":{"section":0,"paragraph":1,"control":0},"properties":{"width":7200}}}
```

```json
{"op":"executeCommand","target":{"documentId":1,"revision":3},"command":{"command":"updateEquationObject","equation":{"section":0,"paragraph":2,"control":0},"properties":{"script":"sqrt {x}","fontSize":1200}}}
```

조회한 주소는 그 문서의 해당 리비전에 속한다. 편집 중 리비전이 바뀌면 다시 조회한다. 성공한 변경 한 번이 실행 취소 한 번에 해당하며, 같은 값으로 저장하면 리비전과 실행 취소 기록이 유지된다.

본문 문단에 직접 속한 개체가 대상이다. 표 셀, 묶음, 머리말과 꼬리말, 주석 안의 개체에는 별도의 소유 주소가 필요하다. 잠금, 크기 보호 또는 상대 크기가 설정된 개체는 읽기 전용이다. 기존 수식이 `maxEquationScriptBytes`를 초과하면 스크립트는 `null`이고 개체는 읽기 전용이다. 변경값의 허용 범위는 `minShapeSize`, `maxShapeSize`, `minEquationFontSize`, `maxEquationFontSize`, `maxEquationScriptBytes`에서 읽는다.

처음 연 파일에서는 `pageSetup`의 `startPosition`으로 해당 구역에서 편집을 시작한다. 구역 전체가 인라인 개체가 들어 있는 문단으로만 구성되어 Native 텍스트 커서를 둘 수 없으면 속성을 읽기 전용으로 표시한다. 이미 편집 중인 문서에서는 다른 구역에 있는 유효한 선택도 유지하면서 속성을 바꿀 수 있다.

## 그림 원본 저장과 개체 삭제

`capabilities.exportPictureOriginal`이 참이면 사용자가 원본 저장을 요청할 때 그림 주소로 바이너리 버퍼를 받는다. 그림 조회, 스크롤, 렌더링에서는 이 요청을 생략한다.

```json
{"op":"exportPictureOriginal","target":{"documentId":1,"revision":2},"address":{"section":0,"paragraph":1,"control":0},"maxOutputBytes":16777216}
```

`pictureOriginal` 응답은 같은 `target`과 `mimeType`, 점을 제외한 `extension`, `buffer`, `byteLength`를 제공한다. 버퍼에는 HWP 또는 HWPX에 내장된 이미지 파일의 바이트가 그대로 들어 있다. 앱은 저장 위치 선택을 취소한 경우에도 버퍼를 해제한다. `maxOutputBytes`는 생략할 수 있으며 최대 128 MiB다. Native worker는 공유 버퍼 예산 안에서 원본을 읽는다.

`capabilities.deleteTableAndPictureObjects`가 참이면 `pictureObject`와 `tableObject` 결과의 `canDelete`를 사용한다. 그림은 본문 문단의 주소를, 표는 그 표의 셀에 있는 유효한 텍스트 위치를 전달한다.

```json
{"op":"executeCommand","target":{"documentId":1,"revision":2},"command":{"command":"deletePictureObject","picture":{"section":0,"paragraph":1,"control":0}}}
```

```json
{"op":"executeCommand","target":{"documentId":1,"revision":2},"command":{"command":"deleteTableObject","position":{"section":0,"paragraph":0,"scalarOffset":0,"cellPath":[{"control":2,"cell":0,"paragraph":0}]}}}
```

삭제는 한 번의 실행 취소 작업으로 기록한다. 응답의 `outcome.selection`은 삭제한 개체의 위치 또는 인접한 편집 가능 문단을 가리킨다. Native는 삭제할 개체가 소유한 표 셀, 묶음의 자식, 글상자와 캡션도 검사한다. 보호 셀이나 잠긴 그림·도형·수식·폼·표를 포함하는 개체는 삭제할 수 없다. 크기만 보호한 개체는 삭제할 수 있다. 잠긴 그림에서도 원본 파일을 저장할 수 있다.

Linux에서 HWP·HWPX 원본 바이트, 저장 후 재열기, 실행 취소·다시 실행, 보호된 개체 및 작은 버퍼 예산을 확인하려면 다음 계약 테스트를 실행한다.

```sh
python3 bindings/Native/tests/native_object_file_actions_contract.py --library /path/to/librhwp_native_ffi.so
python3 bindings/Native/tests/native_protected_object_deletion_contract.py --library /path/to/librhwp_native_ffi.so
```
