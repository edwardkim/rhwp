import type { Surface } from 'canvaskit-wasm';

export interface CanvasKitSurfaceTarget {
  surface: Surface;
  canvas: HTMLCanvasElement;
  backend: 'default' | 'software' | 'webgpu';
  fallbackReason: string | null;
  releaseContext?: () => void;
}

interface Entry {
  target: CanvasKitSurfaceTarget;
  width: number;
  height: number;
}

// Allow an adjacent software page only when both RGBA buffers fit in 8 MiB.
// Keep one surface for a larger page, or when a GPU context owns either target.
const PAIR_PIXELS = 8 * 1024 * 1024 / 4;

export class CanvasKitSurfaceCache {
  private readonly pages = new Map<HTMLCanvasElement, Entry>();
  created = 0;
  reused = 0;

  get(canvas: HTMLCanvasElement, create: () => CanvasKitSurfaceTarget): CanvasKitSurfaceTarget {
    const found = this.pages.get(canvas);
    if (found) {
      this.pages.delete(canvas);
      // WebGPU swapchain textures expire between frames.
      if (found.target.backend !== 'webgpu' && found.width === canvas.width && found.height === canvas.height) {
        this.pages.set(canvas, found);
        this.reused++;
        return found.target;
      }
      this.release(found);
    }
    for (const entry of this.pages.values()) {
      if (this.pages.size === 1 && entry.target.backend === 'software'
        && entry.width * entry.height + canvas.width * canvas.height <= PAIR_PIXELS) break;
      this.pages.delete(entry.target.canvas);
      this.release(entry);
    }
    const target = create();
    // A failed GPU initialization can replace the requested canvas in the DOM.
    const { width, height } = target.canvas;
    if (target.backend !== 'software' || target.canvas !== canvas) this.clear();
    this.pages.set(target.canvas, { target, width, height });
    this.created++;
    return target;
  }

  private release({ target }: Entry): void {
    try {
      // CanvasKit's software surface owns an extra WASM pixel allocation.
      if (typeof target.surface.dispose === 'function') target.surface.dispose();
      else target.surface.delete();
    } finally { target.releaseContext?.(); }
  }

  clear(): void {
    for (const [canvas, entry] of this.pages) {
      this.pages.delete(canvas);
      this.release(entry);
    }
  }
}
