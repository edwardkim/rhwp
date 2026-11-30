package kr.rhwp.raster;

import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.PorterDuff;
import android.graphics.Rect;
import android.graphics.RectF;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.Looper;
import android.view.Surface;
import io.flutter.embedding.engine.plugins.FlutterPlugin;
import io.flutter.plugin.common.MethodCall;
import io.flutter.plugin.common.MethodChannel;
import io.flutter.view.TextureRegistry;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

/** Composites immutable Native raster tiles without transferring their pixels to Dart. */
public final class RhwpRasterPlugin implements FlutterPlugin, MethodChannel.MethodCallHandler {
    private static final long MAX_VIEWPORT_BYTES = 32L * 1024 * 1024;
    private static final long MAX_TILE_BYTES = 64L * 1024 * 1024;
    private static final int MAX_SCENE_ITEMS = 128;
    private static final int MAX_SURFACES = 2;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final Map<Long, Target> targets = new HashMap<>();
    private TextureRegistry textures;
    private MethodChannel channel;
    private HandlerThread renderThread;
    private Handler renderer;
    private boolean attached;
    private boolean nativeAvailable;
    private RhwpGpuPlugin gpu;

    private static native Bitmap nativeGetTile(long id);
    private static native void nativeReleaseTiles(long[] ids);

    @Override
    public void onAttachedToEngine(FlutterPluginBinding binding) {
        gpu = new RhwpGpuPlugin();
        gpu.onAttachedToEngine(binding);
        textures = binding.getTextureRegistry();
        channel = new MethodChannel(binding.getBinaryMessenger(), "rhwp/native_raster");
        channel.setMethodCallHandler(this);
        renderThread = new HandlerThread("RHWP raster presentation");
        renderThread.start();
        renderer = new Handler(renderThread.getLooper());
        attached = true;
        try {
            System.loadLibrary("rhwp_flutter_owner");
            nativeAvailable = true;
        } catch (UnsatisfiedLinkError | SecurityException error) {
            nativeAvailable = false;
        }
    }

    @Override
    public void onDetachedFromEngine(FlutterPluginBinding binding) {
        gpu.onDetachedFromEngine(binding);
        gpu = null;
        attached = false;
        channel.setMethodCallHandler(null);
        List<Target> releasing = new ArrayList<>(targets.values());
        targets.clear();
        for (Target target : releasing) {
            close(target);
        }
        HandlerThread stopping = renderThread;
        renderer.post(() -> main.post(() -> {
            for (Target target : releasing) {
                target.producer.release();
            }
            stopping.quitSafely();
        }));
        channel = null;
        textures = null;
    }

    @Override
    public void onMethodCall(MethodCall call, MethodChannel.Result result) {
        if (!attached) {
            result.error("closed", "The Native raster plugin is detached.", null);
            return;
        }
        try {
            switch (call.method) {
                case "create":
                    create(arguments(call), result);
                    break;
                case "present":
                    present(arguments(call), result);
                    break;
                case "destroy":
                    destroy(arguments(call), result);
                    break;
                case "releaseTiles":
                    releaseTiles(arguments(call), result);
                    break;
                default:
                    result.notImplemented();
            }
        } catch (IllegalArgumentException error) {
            result.error("invalidArgument", error.getMessage(), null);
        } catch (RuntimeException | LinkageError | OutOfMemoryError error) {
            result.error("surfaceUnavailable", "Android could not present the Native raster.", null);
        }
    }

    private void create(Map<?, ?> args, MethodChannel.Result result) {
        if (!nativeAvailable) {
            result.error("unsupported", "The Android Native raster bridge is unavailable.", null);
            return;
        }
        if (targets.size() >= MAX_SURFACES) {
            result.error("surfaceLimit", "The Android raster surface limit was reached.", null);
            return;
        }
        int width = dimension(args, "width");
        int height = dimension(args, "height");
        checkViewport(width, height);
        TextureRegistry.SurfaceProducer producer = textures.createSurfaceProducer(
            TextureRegistry.SurfaceLifecycle.resetInBackground);
        Target target = new Target(producer, width, height);
        try {
            producer.setSize(width, height);
            producer.setCallback(new TextureRegistry.SurfaceProducer.Callback() {
                @Override
                public void onSurfaceCleanup() {
                    onMain(() -> changed(target, false));
                }

                @Override
                public void onSurfaceAvailable() {
                    onMain(() -> changed(target, true));
                }
            });
        } catch (RuntimeException | OutOfMemoryError error) {
            target.closed = true;
            producer.release();
            throw error;
        }
        targets.put(target.id, target);
        result.success(state(target));
    }

    private void changed(Target target, boolean available) {
        changed(target, available, null);
    }

    private void changed(Target target, boolean available, String error) {
        if (target.closed) {
            return;
        }
        synchronized (target) {
            target.generation++;
            target.available = available;
            discardPending(target);
        }
        if (attached && channel != null) {
            Map<String, Object> update = state(target);
            if (error != null) {
                update.put("error", error);
            }
            channel.invokeMethod("surfaceChanged", update);
        }
    }

    private void present(Map<?, ?> args, MethodChannel.Result result) {
        Target target = target(args);
        long frameId = positive(args, "frameId");
        long generation = positive(args, "generation");
        int width = dimension(args, "width");
        int height = dimension(args, "height");
        checkViewport(width, height);
        if (target.width != width || target.height != height) {
            target.width = width;
            target.height = height;
            target.producer.setSize(width, height);
            changed(target, true);
            acknowledge(target, frameId, result, false);
            return;
        }
        if (!target.available || generation != target.generation || frameId <= target.lastFrame) {
            acknowledge(target, frameId, result, false);
            return;
        }
        Surface surface = target.producer.getSurface();
        if (surface == null || !surface.isValid()) {
            acknowledge(target, frameId, result, false);
            return;
        }
        List<RectF> pages = pageRects(args.get("pages"));
        List<Tile> tiles = tileRects(args.get("tiles"));
        Object background = args.get("background");
        if (!(background instanceof Number)) {
            throw new IllegalArgumentException("A raster background color is required.");
        }
        Scene scene = new Scene(frameId, generation, width, height, ((Number) background).intValue(),
            pages, tiles, surface, result);
        synchronized (target) {
            target.lastFrame = frameId;
            discardPending(target);
            target.pending = scene;
            if (!target.draining) {
                target.draining = true;
                renderer.post(() -> drain(target));
            }
        }
    }

    private void drain(Target target) {
        while (true) {
            Scene scene;
            synchronized (target) {
                scene = target.pending;
                target.pending = null;
                if (scene == null) {
                    target.draining = false;
                    return;
                }
            }
            DrawOutcome outcome = draw(target, scene);
            main.post(() -> {
                boolean current = !target.closed && target.available && target.generation == scene.generation;
                if (current && outcome == DrawOutcome.failed) {
                    changed(target, false, "presentationFailed");
                }
                acknowledge(target, scene.frameId, scene.result, current && outcome == DrawOutcome.posted);
            });
        }
    }

    private DrawOutcome draw(Target target, Scene scene) {
        if (target.closed || !target.available || target.generation != scene.generation ||
            target.lastFrame != scene.frameId) {
            return DrawOutcome.stale;
        }
        Canvas canvas = null;
        boolean completed = false;
        try {
            if (target.canvasSurface != scene.surface) {
                target.canvasSurface = scene.surface;
                target.softwareCanvas = false;
            }
            if (!target.softwareCanvas) {
                try {
                    canvas = scene.surface.lockHardwareCanvas();
                } catch (IllegalArgumentException | IllegalStateException | UnsupportedOperationException error) {
                    target.softwareCanvas = true;
                }
            }
            if (canvas == null) {
                canvas = scene.surface.lockCanvas(null);
            }
            canvas.clipRect(new RectF(0, 0, scene.width, scene.height));
            canvas.drawColor(scene.background, PorterDuff.Mode.SRC);
            Paint paint = new Paint(Paint.FILTER_BITMAP_FLAG | Paint.DITHER_FLAG);
            paint.setColor(Color.WHITE);
            for (RectF page : scene.pages) {
                canvas.drawRect(page, paint);
            }
            for (Tile tile : scene.tiles) {
                int saved = canvas.save();
                if (tile.clip != null) {
                    canvas.clipRect(tile.clip);
                }
                Rect source = new Rect(0, 0, tile.bitmap.getWidth(), tile.bitmap.getHeight());
                canvas.drawBitmap(tile.bitmap, source, tile.bounds, paint);
                canvas.restoreToCount(saved);
            }
            completed = !target.closed && target.generation == scene.generation &&
                target.lastFrame == scene.frameId;
        } catch (RuntimeException | OutOfMemoryError error) {
            completed = false;
        } finally {
            if (canvas != null) {
                try {
                    scene.surface.unlockCanvasAndPost(canvas);
                } catch (RuntimeException | OutOfMemoryError error) {
                    completed = false;
                }
            }
        }
        if (target.closed || !target.available || target.generation != scene.generation ||
            target.lastFrame != scene.frameId) {
            return DrawOutcome.stale;
        }
        return completed ? DrawOutcome.posted : DrawOutcome.failed;
    }

    private void destroy(Map<?, ?> args, MethodChannel.Result result) {
        long id = textureId(args);
        Target target = targets.remove(id);
        if (target == null) {
            result.success(null);
            return;
        }
        close(target);
        renderer.post(() -> main.post(() -> {
            target.producer.release();
            result.success(null);
        }));
    }

    private void close(Target target) {
        synchronized (target) {
            target.closed = true;
            target.available = false;
            target.generation++;
            discardPending(target);
        }
    }

    private void discardPending(Target target) {
        Scene pending = target.pending;
        target.pending = null;
        if (pending != null) {
            onMain(() -> acknowledge(target, pending.frameId, pending.result, false));
        }
    }

    private void acknowledge(Target target, long frameId, MethodChannel.Result result, boolean posted) {
        Map<String, Object> response = state(target);
        response.put("frameId", frameId);
        response.put("posted", posted);
        result.success(response);
    }

    private void releaseTiles(Map<?, ?> args, MethodChannel.Result result) {
        List<?> values = list(args.get("ids"), "ids");
        long[] ids = new long[values.size()];
        for (int index = 0; index < ids.length; index++) {
            ids[index] = positiveValue(values.get(index), "tile id");
        }
        if (nativeAvailable) {
            nativeReleaseTiles(ids);
        }
        result.success(null);
    }

    private Target target(Map<?, ?> args) {
        Target target = targets.get(textureId(args));
        if (target == null || target.closed) {
            throw new IllegalArgumentException("The raster surface is closed.");
        }
        return target;
    }

    private static List<RectF> pageRects(Object value) {
        List<?> values = list(value, "pages");
        List<RectF> result = new ArrayList<>(values.size());
        for (Object entry : values) {
            result.add(rect(map(entry), ""));
        }
        return result;
    }

    private static List<Tile> tileRects(Object value) {
        List<?> values = list(value, "tiles");
        List<Tile> result = new ArrayList<>(values.size());
        Set<Long> seen = new HashSet<>();
        long retained = 0;
        for (Object entry : values) {
            Map<?, ?> fields = map(entry);
            long id = positive(fields, "id");
            Bitmap bitmap = nativeGetTile(id);
            if (bitmap == null || bitmap.isRecycled()) {
                throw new IllegalArgumentException("A Native raster tile is unavailable.");
            }
            if (seen.add(id)) {
                retained += bitmap.getAllocationByteCount();
                if (retained > MAX_TILE_BYTES) {
                    throw new IllegalArgumentException("The raster scene exceeds its pixel budget.");
                }
            }
            RectF clip = fields.containsKey("clipLeft") ? rect(fields, "clip") : null;
            result.add(new Tile(bitmap, rect(fields, ""), clip));
        }
        return result;
    }

    private static RectF rect(Map<?, ?> fields, String prefix) {
        String left = prefix.isEmpty() ? "left" : prefix + "Left";
        String top = prefix.isEmpty() ? "top" : prefix + "Top";
        String right = prefix.isEmpty() ? "right" : prefix + "Right";
        String bottom = prefix.isEmpty() ? "bottom" : prefix + "Bottom";
        RectF result = new RectF(coordinate(fields, left), coordinate(fields, top),
            coordinate(fields, right), coordinate(fields, bottom));
        if (result.isEmpty()) {
            throw new IllegalArgumentException("Raster rectangles must have a positive area.");
        }
        return result;
    }

    private static float coordinate(Map<?, ?> values, String name) {
        Object value = values.get(name);
        if (!(value instanceof Number)) {
            throw new IllegalArgumentException("Raster coordinates must be numbers.");
        }
        double number = ((Number) value).doubleValue();
        if (!Double.isFinite(number) || Math.abs(number) > 1000000000) {
            throw new IllegalArgumentException("Raster coordinates must be finite and bounded.");
        }
        return (float) number;
    }

    private static List<?> list(Object value, String name) {
        if (!(value instanceof List) || ((List<?>) value).size() > MAX_SCENE_ITEMS) {
            throw new IllegalArgumentException("The raster " + name + " list is invalid.");
        }
        return (List<?>) value;
    }

    private static long textureId(Map<?, ?> args) {
        Object value = args.get("textureId");
        if (!(value instanceof Integer) && !(value instanceof Long)) {
            throw new IllegalArgumentException("The raster textureId must be an integer.");
        }
        long number = ((Number) value).longValue();
        if (number < 0) {
            throw new IllegalArgumentException("The raster textureId must be nonnegative.");
        }
        return number;
    }

    private static long positive(Map<?, ?> args, String name) {
        return positiveValue(args.get(name), name);
    }

    private static long positiveValue(Object value, String name) {
        if (!(value instanceof Integer) && !(value instanceof Long)) {
            throw new IllegalArgumentException("The raster " + name + " must be an integer.");
        }
        long number = ((Number) value).longValue();
        if (number <= 0) {
            throw new IllegalArgumentException("The raster " + name + " must be positive.");
        }
        return number;
    }

    private static int dimension(Map<?, ?> args, String name) {
        long value = positive(args, name);
        if (value > 8192) {
            throw new IllegalArgumentException("The raster dimensions exceed their limit.");
        }
        return (int) value;
    }

    private static void checkViewport(int width, int height) {
        if ((long) width * height * 4 > MAX_VIEWPORT_BYTES) {
            throw new IllegalArgumentException("The raster viewport exceeds 32 MiB.");
        }
    }

    private static Map<?, ?> arguments(MethodCall call) {
        return map(call.arguments);
    }

    private static Map<?, ?> map(Object value) {
        if (!(value instanceof Map)) {
            throw new IllegalArgumentException("Raster arguments must be maps.");
        }
        return (Map<?, ?>) value;
    }

    private static Map<String, Object> state(Target target) {
        Map<String, Object> result = new HashMap<>();
        result.put("textureId", target.id);
        result.put("generation", target.generation);
        result.put("available", target.available && !target.closed);
        return result;
    }

    private void onMain(Runnable action) {
        if (Looper.myLooper() == Looper.getMainLooper()) {
            action.run();
        } else {
            main.post(action);
        }
    }

    private enum DrawOutcome { posted, stale, failed }

    private static final class Target {
        final TextureRegistry.SurfaceProducer producer;
        final long id;
        volatile long generation = 1;
        volatile boolean available = true;
        volatile boolean closed;
        int width;
        int height;
        volatile long lastFrame;
        boolean draining;
        boolean softwareCanvas;
        Surface canvasSurface;
        Scene pending;

        Target(TextureRegistry.SurfaceProducer producer, int width, int height) {
            this.producer = producer;
            id = producer.id();
            this.width = width;
            this.height = height;
        }
    }

    private static final class Scene {
        final long frameId;
        final long generation;
        final int width;
        final int height;
        final int background;
        final List<RectF> pages;
        final List<Tile> tiles;
        final Surface surface;
        final MethodChannel.Result result;

        Scene(long frameId, long generation, int width, int height, int background,
              List<RectF> pages, List<Tile> tiles, Surface surface, MethodChannel.Result result) {
            this.frameId = frameId;
            this.generation = generation;
            this.width = width;
            this.height = height;
            this.background = background;
            this.pages = pages;
            this.tiles = tiles;
            this.surface = surface;
            this.result = result;
        }
    }

    private static final class Tile {
        final Bitmap bitmap;
        final RectF bounds;
        final RectF clip;

        Tile(Bitmap bitmap, RectF bounds, RectF clip) {
            this.bitmap = bitmap;
            this.bounds = bounds;
            this.clip = clip;
        }
    }
}
