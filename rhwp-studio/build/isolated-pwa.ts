import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { Worker } from 'node:worker_threads';
import type { ResolvedConfig } from 'vite';
import { VitePWA, type ManifestOptions, type VitePWAOptions } from 'vite-plugin-pwa';

// Workbox가 generateSW 중 만든 임시 sw.js는 빌드가 끝나도 남는다.
// HTML과 manifest는 기존 플러그인에서 처리하고 SW 생성만 전용 임시 경로에서 실행한다.
// 현재 설정은 워커로 복제 가능한 generateSW 옵션만 사용한다. 함수형 옵션이나
// pwaAssets를 추가할 때는 전달 방식과 closeBundle의 자산 생성 순서를 함께 확인한다.
//
// 앱 주소(start_url·scope·file_handlers의 action)는 빌드 base를 따른다. start_url과 scope는
// 비워 두면 vite-plugin-pwa가 base로 채우고, action은 여기서 채운다.
type FileHandler = NonNullable<ManifestOptions['file_handlers']>[number];
export type IsolatedPwaOptions = Omit<Partial<VitePWAOptions>, 'manifest'> & {
  manifest?: Omit<Partial<ManifestOptions>, 'file_handlers'> & {
    file_handlers?: (Omit<FileHandler, 'action'> & { action?: string })[];
  };
};

export function isolatedPwa(options: IsolatedPwaOptions) {
  // 같은 플러그인을 다시 설정해도 앞 빌드에서 채운 action을 명시값으로 쓰지 않는다.
  const handlers = options.manifest?.file_handlers;
  const plugins = VitePWA(options as Partial<VitePWAOptions>);
  const buildPlugin = plugins.find(plugin => plugin.name === 'vite-plugin-pwa:build');
  if (!buildPlugin?.closeBundle) throw new Error('Missing vite-plugin-pwa build hook');

  // vite-plugin-pwa는 configResolved에서 options를 읽으므로 그보다 먼저 실행한다.
  plugins.unshift({
    name: 'rhwp:pwa-base-file-handlers',
    enforce: 'pre',
    configResolved(resolved) {
      const manifest = options.manifest;
      // action을 앞에 두어 `/rhwp/` 빌드의 manifest가 고치기 전과 바이트까지 같게 한다.
      if (manifest && handlers) {
        manifest.file_handlers = handlers.map(({ action, ...handler }) => ({
          action: action ?? resolved.base,
          ...handler,
        }));
      }
    },
  });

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
