import { blake3 } from '@noble/hashes/blake3.js';
import { bytesToHex } from '@noble/hashes/utils.js';
import type { LayerResources } from './types.ts';

type ResourcePayload = Uint8Array | string;
interface ResourceEntry { payload: ResourcePayload; bytes: number }

const MAX_IMAGE_BYTES = 18 * 1024 * 1024;
const utf8 = new TextEncoder();

/** The result belongs to the caller. Only a newly retained key needs another copy. */
function imageBytes(payload: Uint8Array | number[] | string): Uint8Array {
  if (typeof payload === 'string') {
    if (payload.length > 24 * 1024 * 1024) throw new Error('image resource exceeds bounds');
    const decoder = Uint8Array as typeof Uint8Array & { fromBase64?: (input: string) => Uint8Array };
    if (typeof decoder.fromBase64 === 'function') return decoder.fromBase64(payload);
    const binary = atob(payload);
    const bytes = new Uint8Array(binary.length);
    for (let i = 0; i < bytes.length; i++) bytes[i] = binary.charCodeAt(i);
    return bytes;
  }
  if (payload instanceof Uint8Array) {
    if (payload.length > MAX_IMAGE_BYTES) throw new Error('image resource exceeds bounds');
    // Snapshot before hashing. Buffer.slice() would alias the source view.
    return new Uint8Array(payload);
  }
  if (!Array.isArray(payload) || payload.length > MAX_IMAGE_BYTES) throw new Error('invalid image resource');
  const bytes = new Uint8Array(payload.length);
  for (let i = 0; i < bytes.length; i++) {
    const byte = payload[i];
    if (!Number.isInteger(byte) || byte < 0 || byte > 255) throw new Error('invalid image resource');
    bytes[i] = byte;
  }
  return bytes;
}

function copy(payload: ResourcePayload): ResourcePayload {
  return typeof payload === 'string' ? payload : new Uint8Array(payload);
}

/** Content-key hints never depend on page-local indices or on mutable caller-owned byte arrays. */
export class LayerResourceStore {
  private readonly entries = new Map<string, ResourceEntry>();
  private retainedBytes = 0;
  private static readonly MAX_ENTRIES = 256;
  private static readonly MAX_BYTES = 64 * 1024 * 1024;

  clear(): void { this.entries.clear(); this.retainedBytes = 0; }

  knownImageKeys(): string[] { return [...this.entries.keys()].filter(key => key.startsWith('img:')); }
  knownSvgKeys(): string[] { return [...this.entries.keys()].filter(key => key.startsWith('svg:')); }

  diagnostics(): { entries: number; bytes: number } { return { entries: this.entries.size, bytes: this.retainedBytes }; }

  hydrate(resources: LayerResources | undefined): LayerResources | undefined {
    if (!resources) return resources;
    // Hints refer only to the keys offered before this call. Stage LRU updates
    // until both tables validate, without cloning the entire retained map.
    const pending = new Map<string, ResourceEntry>();
    const remember = (key: string, payload: ResourcePayload, bytes: number) => {
      const existing = pending.get(key) ?? this.entries.get(key);
      pending.delete(key);
      pending.set(key, existing ?? { payload: copy(payload), bytes });
    };
    let hydratedBytes = 0;
    const resolve = (kind: 'img' | 'svg', payloads: LayerResources['images'], keys: string[] | undefined) => {
      if (!payloads) return undefined;
      if (!Array.isArray(payloads) || payloads.length > 4096) throw new Error('layer resource table exceeds bounds');
      return Array.from({ length: payloads.length }, (_, index) => {
        const key = keys?.[index];
        const payload = payloads[index];
        if (payload === undefined) {
          const cached = typeof key === 'string' ? this.entries.get(key) : undefined;
          if (!cached || !key?.startsWith(`${kind}:`)) throw new Error(`missing ${kind} resource hint at index ${index}`);
          hydratedBytes += cached.bytes;
          if (hydratedBytes > LayerResourceStore.MAX_BYTES) throw new Error('hydrated layer resources exceed byte budget');
          remember(key, cached.payload, cached.bytes);
          return copy(cached.payload);
        }
        let bytes: Uint8Array;
        let value: ResourcePayload;
        if (kind === 'svg') {
          if (typeof payload !== 'string' || payload.length > 4 * 1024 * 1024) throw new Error('invalid SVG resource');
          bytes = utf8.encode(payload); value = payload;
          if (bytes.length > 4 * 1024 * 1024) throw new Error('SVG resource exceeds bounds');
        } else {
          bytes = imageBytes(payload);
          if (bytes.length > MAX_IMAGE_BYTES) throw new Error('image resource exceeds bounds');
          value = bytes;
        }
        hydratedBytes += bytes.length;
        if (hydratedBytes > LayerResourceStore.MAX_BYTES) throw new Error('hydrated layer resources exceed byte budget');
        if (key !== undefined) {
          const expected = `${kind}:blake3:${bytes.length}:${bytesToHex(blake3(bytes))}`;
          if (key !== expected) throw new Error(`invalid ${kind} content-addressed resource key`);
          remember(key, value, bytes.length);
        }
        return value;
      });
    };
    const hydrated = { ...resources,
      images: resolve('img', resources.images, resources.imageKeys),
      svgFragments: resolve('svg', resources.svgFragments, resources.svgKeys) as Array<string | undefined> | undefined,
    };
    for (const [key, entry] of pending) this.retain(key, entry);
    return hydrated;
  }

  private retain(key: string, entry: ResourceEntry): void {
    if (this.entries.delete(key)) { this.entries.set(key, entry); return; }
    while (this.entries.size >= LayerResourceStore.MAX_ENTRIES || this.retainedBytes + entry.bytes > LayerResourceStore.MAX_BYTES) {
      const oldest = this.entries.keys().next().value;
      if (oldest === undefined) break;
      this.retainedBytes -= this.entries.get(oldest)!.bytes;
      this.entries.delete(oldest);
    }
    this.entries.set(key, entry);
    this.retainedBytes += entry.bytes;
  }
}
