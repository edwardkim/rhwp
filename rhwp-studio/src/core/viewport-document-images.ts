import {
  CANVASKIT_MAX_DECODED_IMAGE_PIXELS, CANVASKIT_MAX_ENCODED_IMAGE_BASE64_LENGTH,
  CANVASKIT_MAX_IMAGE_DIMENSION,
} from '../view/canvaskit/image-header.ts';

export interface ViewportImagePlacement {
  width: number; height: number; left: number; top: number;
  matrix: [number, number, number, number, number, number];
  dst: [number, number, number, number];
  src: [number, number, number, number] | null;
  smoothing: boolean; quality: ImageSmoothingQuality;
}

type Resource = [key: string, mime: string, bytes: Uint8Array, placement: string];
type Decode = (mime: string, bytes: Uint8Array, placement: ViewportImagePlacement) => Promise<ImageBitmap>;

function imageResources(error: unknown): error is Resource[] {
  return Array.isArray(error) && error.length > 0 && error.every(item =>
    Array.isArray(item) && item.length === 4 && typeof item[0] === 'string'
    && /^[a-f0-9]{16}$/.test(item[0]) && typeof item[1] === 'string' && item[2] instanceof Uint8Array && typeof item[3] === 'string');
}

function checkDimensions(width: number, height: number) {
  if (!Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width < 1 || height < 1
    || width > CANVASKIT_MAX_IMAGE_DIMENSION || height > CANVASKIT_MAX_IMAGE_DIMENSION
    || width * height > CANVASKIT_MAX_DECODED_IMAGE_PIXELS) {
    throw new Error('쪽에 포함된 이미지의 디코딩 크기 한도를 초과했습니다.');
  }
}

/** Run the same drawImage call on a transparent, device-aligned piece of the destination. */
async function replayImage(image: CanvasImageSource, placement: ViewportImagePlacement): Promise<ImageBitmap> {
  const { width, height, left, top, matrix: [a, b, c, d, e, f], dst, src } = placement;
  // Preserve the page's device origin even for a fractional/rotated crop.
  // Moving the SVG transform to a local tile changes the browser's sampling.
  checkDimensions(left + width, top + height);
  const surface = new OffscreenCanvas(left + width, top + height);
  const context = surface.getContext('2d');
  if (!context) throw new Error('이미지 디코딩용 Canvas2D를 열 수 없습니다.');
  context.imageSmoothingEnabled = placement.smoothing;
  context.imageSmoothingQuality = placement.quality;
  context.setTransform(a, b, c, d, e, f);
  if (src) context.drawImage(image, ...src, ...dst);
  else context.drawImage(image, ...dst);
  return left || top ? createImageBitmap(surface, left, top, width, height) : surface.transferToImageBitmap();
}

/** SVG-as-image uses the browser's isolated image document, including embedded WMF raster layers. */
export async function decodeViewportHostImage(mime: string, bytes: Uint8Array<ArrayBuffer>, placement: ViewportImagePlacement, signal: AbortSignal): Promise<ImageBitmap> {
  signal.throwIfAborted();
  if (mime !== 'image/svg+xml') throw new Error('지원하지 않는 벡터 이미지 형식입니다.');
  const image = new Image();
  const url = URL.createObjectURL(new Blob([bytes], { type: mime }));
  const abort = () => image.removeAttribute('src');
  signal.addEventListener('abort', abort, { once: true });
  try {
    image.src = url;
    await image.decode();
    signal.throwIfAborted();
    checkDimensions(image.naturalWidth, image.naturalHeight);
    return replayImage(image, placement);
  } finally {
    abort();
    signal.removeEventListener('abort', abort);
    URL.revokeObjectURL(url);
  }
}

/** A frame is published only after every image on its requested pages has painted. */
export class ViewportDocumentImages {
  private readonly cached = new Map<string, number>();
  private pixels = 0;

  private readonly supply: (key: string, canvas?: OffscreenCanvas) => void;
  private readonly decodeVector: Decode;

  constructor(supply: (key: string, canvas?: OffscreenCanvas) => void, decodeVector: Decode) {
    this.supply = supply;
    this.decodeVector = decodeVector;
  }

  close(): void {
    for (const key of this.cached.keys()) this.supply(key);
    this.cached.clear();
    this.pixels = 0;
  }

  async paint<T>(paint: () => T, signal?: AbortSignal): Promise<T> {
    const needed = new Set<string>();
    for (;;) {
      signal?.throwIfAborted();
      try { return paint(); }
      catch (error) {
        if (!imageResources(error)) throw error;
        for (const [key, mime, bytes, geometry] of error) {
          signal?.throwIfAborted();
          if (needed.has(key)) throw new Error('브라우저가 준비한 이미지를 쪽에 그릴 수 없습니다.');
          needed.add(key);
          if (Math.ceil(bytes.byteLength / 3) * 4 > CANVASKIT_MAX_ENCODED_IMAGE_BASE64_LENGTH) {
            throw new Error('쪽에 포함된 이미지의 입력 크기 한도를 초과했습니다.');
          }
          const placement: ViewportImagePlacement = JSON.parse(geometry);
          let bitmap: ImageBitmap;
          if (mime === 'image/svg+xml') {
            bitmap = await this.decodeVector(mime, bytes, placement);
          } else {
            const raster = await createImageBitmap(new Blob([bytes.slice().buffer], { type: mime }));
            try { bitmap = await replayImage(raster, placement); } finally { raster.close(); }
          }
          try {
            signal?.throwIfAborted();
            checkDimensions(bitmap.width, bitmap.height);
            const size = bitmap.width * bitmap.height;
            for (const [previousKey, previousSize] of this.cached) {
              if (this.pixels + size <= CANVASKIT_MAX_DECODED_IMAGE_PIXELS) break;
              if (needed.has(previousKey)) continue;
              this.supply(previousKey);
              this.cached.delete(previousKey);
              this.pixels -= previousSize;
            }
            if (this.pixels + size > CANVASKIT_MAX_DECODED_IMAGE_PIXELS) {
              throw new Error('가시 쪽의 디코딩 이미지가 캐시 한도를 초과했습니다.');
            }
            const surface = new OffscreenCanvas(bitmap.width, bitmap.height);
            const transfer = surface.getContext('bitmaprenderer');
            if (transfer) transfer.transferFromImageBitmap(bitmap);
            else {
              const context = surface.getContext('2d');
              if (!context) throw new Error('디코딩한 이미지를 워커에 등록할 수 없습니다.');
              context.drawImage(bitmap, 0, 0);
            }
            this.supply(key, surface);
            this.cached.set(key, size);
            this.pixels += size;
          } finally { bitmap.close(); }
        }
      }
    }
  }
}
