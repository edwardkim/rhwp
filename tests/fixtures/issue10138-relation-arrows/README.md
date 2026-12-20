# #10260 관계 화살표 출력 대조용 입력

`4782f3f6ab976071f88e4d034ac9a30566ad713e`에서 빌드한 CLI로 [빈 용지](../../../samples/issue8927/base-a4.hwp)에 수식을 하나씩 넣었다. [수식과 파일 SHA-256](../../../mydocs/pr/assets/pr10260/examples.tsv)은 `case` 열에 있는 이름에 `.hwp`를 붙이면 대응한다. 왼쪽·오른쪽·양방향·긴 화살표와 위에 글자가 있는 화살표를 다룬다.

```bash
rhwp edit insert-equation samples/issue8927/base-a4.hwp --script 'A REL rarrow {x} {y} B' -o output/right.hwp
```

이 파일들은 [#10138](https://github.com/edwardkim/rhwp/issues/10138)의 절차로 만든 합성 입력이다. CLI의 화면·인쇄 SVG, PNG, PDF와 Chrome Canvas2D 화면·인쇄 경로를 대조했다. 독립 시각 판정은 [검토 기록](../../../mydocs/pr/pr_10260_review.md)에 연결한 한컴 저장본과 데스크톱 Print PDF를 사용했다.
