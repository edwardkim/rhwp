// Worker마다 Workbox와 temp-dir 모듈을 새로 로드한다. 부모의 임시 경로와 모듈 캐시는 공유하지 않는다.
import { workerData } from 'node:worker_threads';
import { resolveConfig } from 'vite';
import { VitePWA } from 'vite-plugin-pwa';

const { options, config } = workerData;
const resolved = await resolveConfig({
  ...config,
  configFile: false,
  plugins: VitePWA(options),
}, 'build', 'production', 'production');
const pwa = resolved.plugins.find(plugin => plugin.name === 'vite-plugin-pwa');
await pwa.api.generateSW();
