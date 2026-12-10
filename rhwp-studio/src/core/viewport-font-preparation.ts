import { selectCollectionFont } from './sfnt-names.ts';
import type { ViewportFont } from './viewport-document-protocol';

export type ViewportHelperCount = 0 | 1 | 2;

interface FontSlot {
  worker?: Worker;
  tail: Promise<void>;
  unavailable: boolean;
  interrupt?: () => void;
}

/** Local TTC faces can be prepared independently. Source order still determines
 * which font the document owner installs last for a given CSS family. */
export class ViewportFontPreparation {
  private readonly slots: FontSlot[];
  private readonly createWorker: () => Worker;
  private next = 0;
  private closed = false;

  constructor(count: ViewportHelperCount, createWorker = () =>
    new Worker(new URL('./viewport-font.worker.ts', import.meta.url), { type: 'module' })) {
    this.createWorker = createWorker;
    this.slots = Array.from({ length: Math.max(0, Math.min(2, count)) }, () => ({
      tail: Promise.resolve(), unavailable: false,
    }));
  }

  async prepare(fonts: ViewportFont[], signal?: AbortSignal): Promise<ViewportFont[]> {
    signal?.throwIfAborted();
    if (this.closed) throw new Error('문서가 닫혔습니다.');
    const groups = new Map<ArrayBuffer, Map<string, ArrayBuffer | null>>();
    for (const font of fonts) {
      if (!font.postscriptName || font.bytes.byteLength < 4
          || new DataView(font.bytes).getUint32(0) !== 0x74746366) continue;
      let faces = groups.get(font.bytes);
      if (!faces) { faces = new Map(); groups.set(font.bytes, faces); }
      faces.set(font.postscriptName, null);
    }
    await Promise.all(Array.from(groups, async ([source, faces]) => {
      const names = Array.from(faces.keys());
      const selected = await this.select(source, names, signal);
      names.forEach((name, index) => faces.set(name, selected[index]));
    }));
    signal?.throwIfAborted();
    return fonts.flatMap(font => {
      const faces = groups.get(font.bytes);
      if (!faces || !font.postscriptName) return [font];
      const bytes = faces.get(font.postscriptName);
      return bytes ? [{ ...font, bytes }] : [];
    });
  }

  private select(bytes: ArrayBuffer, postscriptNames: string[], signal?: AbortSignal): Promise<(ArrayBuffer | null)[]> {
    const onOwner = async () => {
      const faces: (ArrayBuffer | null)[] = [];
      for (const name of postscriptNames) {
        if (signal) {
          // A scroll can supersede the request between faces even without helpers.
          await new Promise<void>(resolve => setTimeout(resolve, 0));
          signal.throwIfAborted();
        }
        faces.push(selectCollectionFont(bytes, name)?.bytes ?? null);
      }
      return faces;
    };
    if (!this.slots.length) return onOwner();
    const slot = this.slots[this.next++ % this.slots.length];
    const result = slot.tail.then(async () => {
      if (this.closed) throw new Error('문서가 닫혔습니다.');
      signal?.throwIfAborted();
      if (slot.unavailable) return onOwner();
      const cancel = () => slot.interrupt?.();
      signal?.addEventListener('abort', cancel, {once: true});
      try {
        const worker = slot.worker ??= this.createWorker();
        return await new Promise<(ArrayBuffer | null)[]>((resolve, reject) => {
          slot.interrupt = () => reject(new Error('글꼴 워커가 중단되었습니다.'));
          worker.onerror = event => {
            event.preventDefault();
            slot.interrupt?.();
          };
          worker.onmessageerror = slot.interrupt;
          worker.onmessage = (event: MessageEvent<(ArrayBuffer | null)[]>) => resolve(event.data);
          // One copy per collection, even if several requested families share it.
          // Keep the owner’s copy for recovery if a worker fails.
          worker.postMessage({ bytes, postscriptNames });
        });
      } catch (error) {
        slot.worker?.terminate();
        slot.worker = undefined;
        signal?.throwIfAborted();
        if (this.closed) throw error;
        slot.unavailable = true;
        return onOwner();
      } finally {
        signal?.removeEventListener('abort', cancel);
        slot.interrupt = undefined;
        if (slot.worker) {
          slot.worker.onmessage = null;
          slot.worker.onmessageerror = null;
          slot.worker.onerror = null;
        }
      }
    });
    slot.tail = result.then(() => {}, () => {});
    return result;
  }

  close(): void {
    this.closed = true;
    for (const slot of this.slots) {
      slot.interrupt?.();
      slot.worker?.terminate();
    }
  }
}
