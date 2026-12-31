import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const studioRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const require = createRequire(import.meta.url);

// 테스트 등록 전 컴파일이나 모듈 초기화가 실패해도 임시 출력은 남기지 않는다.
export function loadCompiledEngine(prefix: string, label: string, modules: string[]) {
  const runtimeRoot = mkdtempSync(path.join(tmpdir(), prefix));
  try {
    // Windows의 `.bin/tsc`는 확장자가 없는 셸 스크립트이고, Node는 셸 없이 실행하는
    // `.cmd`를 차단한다(CVE-2024-27980). 이 경우 spawnSync의 status가 null이 된다.
    // 모든 OS에서 같은 방식으로 실행하도록 현재 Node로 TypeScript의 JS 진입점을 호출한다.
    const compiler = process.env.RHWP_STUDIO_TSC ?? process.execPath;
    const compilerArgs = process.env.RHWP_STUDIO_TSC
      ? []
      : [path.join(studioRoot, 'node_modules', 'typescript', 'bin', 'tsc')];
    const compilation = spawnSync(compiler, [
      ...compilerArgs,
      '--ignoreConfig',
      ...modules.map(name => `src/engine/${name}.ts`),
      '--target', 'ES2022',
      '--module', 'commonjs',
      '--rewriteRelativeImportExtensions',
      '--rootDir', '..',
      '--outDir', runtimeRoot,
      '--listEmittedFiles',
      '--skipLibCheck',
      '--noCheck',
    ], {
      cwd: studioRoot,
      encoding: 'utf8',
    });

    assert.equal(
      compilation.status,
      0,
      `${label} compile failed:\n${compilation.stdout}${compilation.stderr}`,
    );

    // Type-only imports also enter the compiler program. Shared sources must stay
    // inside the owned temporary tree rather than emit beside workspace inputs.
    for (const line of compilation.stdout.split(/\r?\n/).filter(line => line.startsWith('TSFILE: '))) {
      const relative = path.relative(runtimeRoot, line.slice(8).trim());
      assert.ok(relative !== '..' && !relative.startsWith(`..${path.sep}`) && !path.isAbsolute(relative),
        `test compiler escaped temporary output: ${line}`);
    }

    return modules.map(name => require(path.join(runtimeRoot, 'rhwp-studio', 'src', 'engine', `${name}.js`)));
  } finally {
    rmSync(runtimeRoot, { recursive: true, force: true });
  }
}
