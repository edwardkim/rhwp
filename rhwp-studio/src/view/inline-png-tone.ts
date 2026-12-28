type ImageToneInput = {
  mime?: unknown;
  fillMode?: unknown;
  bakedWatermark?: unknown;
  effect?: unknown;
  brightness?: unknown;
  contrast?: unknown;
};

function validTone(value: unknown): boolean {
  return value === undefined ||
    (typeof value === 'number' && Number.isInteger(value) && Math.abs(value) <= 100);
}

/** #10825 본문 PNG에 남은 회색조와 70/−50 색조만 인쇄와 같은 픽셀 변환을 쓴다. */
export function usesInlinePngTone(op: ImageToneInput): boolean {
  if (op.mime !== 'image/png' || op.fillMode != null || op.bakedWatermark ||
      !validTone(op.brightness) || !validTone(op.contrast)) return false;
  // 역순 회색조는 별도 워터마크 합성이다. 이미 보정된 그림은 realPic 0/0으로 온다.
  if (op.effect === 'grayScale') return !(op.brightness === -50 && op.contrast === 70);
  return (op.effect === 'realPic' || op.effect === undefined) &&
    op.brightness === 70 && op.contrast === -50;
}
