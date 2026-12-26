import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { Worker } from 'node:worker_threads';
import type { ResolvedConfig } from 'vite';
import { VitePWA, type VitePWAOptions } from 'vite-plugin-pwa';

// Workbox가 generateSW 중 만든 임시 sw.js는 빌드가 끝나도 남는다.
// HTML과 manifest는 기존 플러그인에서 처리하고 SW 생성만 전용 임시 경로에서 실행한다.
// 현재 설정은 워커로 복제 가능한 generateSW 옵션만 사용한다. 함수형 옵션이나
// pwaAssets를 추가할 때는 전달 방식과 closeBundle의 자산 생성 순서를 함께 확인한다.
export function isolatedPwa(options: Partial<VitePWAOptions>) {
  const plugins = VitePWA(options);
  const buildPlugin = plugins.find(plugin => plugin.name === 'vite-plugin-pwa:build');
  if (!buildPlugin?.closeBundle) throw new Error('Missing vite-plugin-pwa build hook');

  let config: ResolvedConfig;
  plugins.push({
    name: 'rhwp:pwa-build-config',
    configResolved(resolved) { config = resolved; },
  });
  buildPlugin.closeBundle = {
    sequential: true,
    async handler(error) {
      if (error || config.build.ssr) return;

      const { root, base, publicDir, mode, logLevel, build } = config;
      const { outDir, assetsDir, sourcemap } = build;
      // Workbox는 절대 경로에 'workbox'가 있으면 런타임 청크로 분류한다.
      const temp = mkdtempSync(join(tmpdir(), 'rhwp-pwa-'));
      try {
        await new Promise<void>((resolve, reject) => {
          const worker = new Worker(join(import.meta.dirname, 'pwa-worker.mjs'), {
            env: { ...process.env, TMPDIR: temp, TEMP: temp, TMP: temp },
            workerData: {
              options,
              config: { root, base, publicDir, mode, logLevel, build: { outDir, assetsDir, sourcemap } },
            },
          });
          let failure: Error | undefined;
          worker.once('error', err => { failure = err; });
          worker.once('exit', code => {
            if (failure) reject(failure);
            else if (code !== 0) reject(new Error(`PWA worker exited with code ${code}`));
            else resolve();
          });
        });
      } finally {
        rmSync(temp, { recursive: true, force: true });
      }
    },
  };
  return plugins;
}
