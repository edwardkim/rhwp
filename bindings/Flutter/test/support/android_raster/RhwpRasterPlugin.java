package kr.rhwp.raster;

import android.graphics.Bitmap;
import java.util.ArrayList;

public final class RhwpRasterPlugin {
    private static native long nativeStore(int width, int height, int stride, boolean fail);
    private static native Bitmap nativeGetTile(long id);
    private static native void nativeReleaseTiles(long[] ids);
    private static native long nativeOwner(String library);
    private static native long nativeOwnerTile(long owner, boolean claim);
    private static native boolean nativeCloseOwner(long owner);
    private static native void nativeReleaseOwner();

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static void release(ArrayList<Long> ids) {
        long[] values = ids.stream().mapToLong(Long::longValue).toArray();
        nativeReleaseTiles(values);
    }

    public static void main(String[] args) {
        System.load(args[0]);
        long id = nativeStore(4, 3, 16, false);
        check(id > 0, "store");
        Bitmap retained = nativeGetTile(id);
        check(retained != null && retained.density == 0 && retained.premultiplied, "bitmap format");
        for (int i = 0; i < 48; i++) check((retained.pixels.get(i) & 255) == i % 251, "direct pixels");
        nativeReleaseTiles(new long[] {id, id});
        check(nativeGetTile(id) == null, "release is idempotent");
        check(retained.pixels.get(1) == 1, "in-flight scene reference survives release");

        Bitmap.extraStride = 8;
        long padded = nativeStore(4, 3, 20, false);
        Bitmap image = nativeGetTile(padded);
        check(image != null && padded != id, "unique ids and padded bitmap");
        for (int y = 0; y < 3; y++) {
            for (int x = 0; x < 16; x++) check((image.pixels.get(y * 24 + x) & 255) == (y * 20 + x) % 251, "row stride");
            for (int x = 16; x < 24; x++) check(image.pixels.get(y * 24 + x) == 0, "zeroed bitmap padding");
        }
        nativeReleaseTiles(new long[] {padded});
        Bitmap.extraStride = 0;
        check(nativeStore(0, 1, 4, false) == 0, "empty dimensions");
        check(nativeStore(4, 4, 15, false) == 0, "short stride");
        check(nativeStore(16385, 1, 65540, false) == 0, "dimension limit");
        check(nativeStore(4, 4, 16, true) == 0, "failed copy");

        ArrayList<Long> ids = new ArrayList<>();
        for (int i = 0; i < 128; i++) {
            long tile = nativeStore(4, 4, 16, false);
            check(tile > 0, "count reservation " + i);
            ids.add(tile);
        }
        check(nativeStore(4, 4, 16, false) == 0, "tile count limit");
        release(ids);
        ids.clear();
        for (int i = 0; i < 4; i++) {
            long tile = nativeStore(1024, 4096, 4096, false);
            check(tile > 0, "byte reservation " + i);
            ids.add(tile);
        }
        check(nativeStore(1, 1, 4, false) == 0, "native byte limit");
        release(ids);
        long reused = nativeStore(4, 4, 16, false);
        check(reused > 0, "credits restored");
        nativeReleaseOwner();
        check(nativeGetTile(reused) == null, "owner clears tiles");

        ArrayList<Thread> threads = new ArrayList<>();
        java.util.concurrent.atomic.AtomicReference<Throwable> failure = new java.util.concurrent.atomic.AtomicReference<>();
        for (int i = 0; i < 8; i++) {
            Thread worker = new Thread(() -> {
                try {
                    for (int iteration = 0; iteration < 40; iteration++) {
                        long tile = nativeStore(4, 4, 16, false);
                        check(tile > 0, "concurrent store");
                        Bitmap held = nativeGetTile(tile);
                        nativeReleaseTiles(new long[] {tile, tile});
                        check(held != null && held.pixels.get(7) == 7, "concurrent scene reference");
                    }
                } catch (Throwable error) { failure.compareAndSet(null, error); }
            });
            threads.add(worker);
            worker.start();
        }
        for (Thread worker : threads) {
            try { worker.join(10000); } catch (InterruptedException error) { throw new AssertionError(error); }
            check(!worker.isAlive(), "registry thread did not finish");
        }
        if (failure.get() != null) throw new AssertionError(failure.get());

        long owner = nativeOwner(args[1]);
        check(owner != 0, "native dispatcher starts");
        long unclaimed = nativeOwnerTile(owner, false);
        check(unclaimed > 0 && nativeGetTile(unclaimed) == null, "unclaimed reply releases tile");
        check(nativeCloseOwner(owner), "unclaimed owner cleanup");
        owner = nativeOwner(args[1]);
        long claimed = nativeOwnerTile(owner, true);
        check(claimed > 0 && nativeGetTile(claimed) != null, "claimed reply transfers tile");
        check(nativeCloseOwner(owner), "claimed owner cleanup");
        check(nativeGetTile(claimed) == null, "owner close removes leftover claimed tiles");
        System.out.println("Android raster JNI ownership, direct/strided pixels, bounds and credits passed");
    }
}
