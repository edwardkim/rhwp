import type { LayerTextStyle } from '../../core/types.ts';

/** 양각·음각의 두 겹. 크기에서 간격을 다시 계산하지 않고 공통 producer의 결과를 소비한다. */
export function textReliefPasses(style: LayerTextStyle): readonly { offset: number; color: string }[] {
  const passes = style.reliefPasses;
  if (!Array.isArray(passes) || passes.length !== 2
    || !passes.every(pass => Number.isFinite(pass?.offset) && typeof pass.color === 'string')) {
    throw new Error('Invalid resolved text relief passes');
  }
  return passes;
}
