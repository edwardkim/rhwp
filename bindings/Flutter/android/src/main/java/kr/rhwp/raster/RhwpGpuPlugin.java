package kr.rhwp.raster;

import android.os.Handler;
import android.os.HandlerThread;
import android.os.Looper;
import android.view.Surface;
import io.flutter.embedding.engine.plugins.FlutterPlugin;
import io.flutter.plugin.common.EventChannel;
import io.flutter.plugin.common.MethodCall;
import io.flutter.plugin.common.MethodChannel;
import io.flutter.view.TextureRegistry;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.atomic.AtomicLong;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** Replays immutable Native snapshots through Ganesh GLES into a Surface queue. */
public final class RhwpGpuPlugin implements FlutterPlugin, MethodChannel.MethodCallHandler, EventChannel.StreamHandler {
    private static final int MAX_TARGETS = 2, MAX_TOMBSTONES = 8, MAX_PAGES = 4;
    private static final int MAX_SURFACE_RETRIES = 4;
    private static final long MAX_PIXELS = 8L * 1024 * 1024;
    private static final AtomicLong NEXT_DEVICE = new AtomicLong(1);
    private static final Object CREDITS = new Object();
    private static final List<Retirement> RETIREMENTS = new ArrayList<>();
    private static int registrationCredits;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final Map<Long, Target> targets = new LinkedHashMap<>();
    private final Factory factory;
    private TextureRegistry textures;
    private MethodChannel channel;
    private EventChannel events;
    private EventChannel.EventSink eventSink;
    private HandlerThread thread;
    private Handler renderer;
    private boolean attached;

    interface NativeApi {
        Map<String, Object> info();
        void attach(Surface surface, int width, int height);
        Map<String, Object> metadata(Map<String, Object> request);
        Map<String, Object> render(Frame frame);
        void swap();
        Map<String, Object> trim(Map<String, Object> request);
        void close();
    }
    interface Factory { NativeApi create(String path, long generation); }
    static final class Failure extends RuntimeException {
        private static final long serialVersionUID = 1L;
        final String code;
        Failure(String code, String message) { super(message); this.code = code; }
    }
    public RhwpGpuPlugin() { this(JniApi::new); }
    RhwpGpuPlugin(Factory factory) { this.factory = factory; }

    @Override
    public void onAttachedToEngine(FlutterPluginBinding binding) {
        textures = binding.getTextureRegistry();
        channel = new MethodChannel(binding.getBinaryMessenger(), "rhwp_native/texture_android");
        channel.setMethodCallHandler(this);
        events = new EventChannel(binding.getBinaryMessenger(), "rhwp_native/texture_android/events");
        events.setStreamHandler(this);
        thread = new HandlerThread("RHWP GLES presentation");
        thread.start();
        renderer = new Handler(thread.getLooper());
        attached = true;
    }
    @Override
    public void onDetachedFromEngine(FlutterPluginBinding binding) {
        attached = false;
        channel.setMethodCallHandler(null);
        EventChannel.EventSink sink = eventSink;
        eventSink = null;
        events.setStreamHandler(null);
        if (sink != null) {
            try { sink.endOfStream(); } catch (RuntimeException | LinkageError error) { /* Engine detached. */ }
        }
        for (Target target : new ArrayList<>(targets.values())) close(target, null);
        HandlerThread stopping = thread;
        renderer.post(() -> main.post(stopping::quitSafely));
        channel = null;
        events = null;
        textures = null;
    }
    @Override
    public void onListen(Object arguments, EventChannel.EventSink sink) {
        eventSink = sink;
        for (Target target : targets.values()) notifyReady(target);
    }
    @Override
    public void onCancel(Object arguments) { eventSink = null; }
    private void notifyReady(Target target) {
        synchronized (target) {
            if (target.renderedStamp == null || target.closing || target.noticePending) return;
            target.noticePending = true;
        }
        main.post(() -> {
            Map<String, Object> notice;
            synchronized (target) {
                target.noticePending = false;
                if (!attached || eventSink == null || target.closing || target.renderedStamp == null) return;
                String kind = target.hasFrame && target.errorCode.isEmpty() ? "producerReady" : "producerUnavailable";
                notice = map("event", kind, "textureId", target.id,
                        "deviceGeneration", target.device, "serial", target.frames,
                        "renderedSerial", target.rendered, "stamp", target.renderedStamp,
                        "renderedStamp", target.renderedStamp);
            }
            EventChannel.EventSink sink = eventSink;
            if (sink == null) return;
            try { sink.success(notice); }
            catch (RuntimeException | LinkageError error) {
                eventSink = null;
                try { sink.endOfStream(); } catch (RuntimeException | LinkageError ignored) { /* Polling remains valid. */ }
            }
        });
    }
    @Override
    public void onMethodCall(MethodCall call, MethodChannel.Result result) {
        if (!attached) { result.error("closed", "The Native GPU plugin is detached.", null); return; }
        try {
            Map<?, ?> args = arguments(call.arguments);
            switch (call.method) {
                case "capabilities":
                    result.success(map("tileGroups", false, "cacheTrim", true));
                    break;
                case "create": create(args, result); break;
                case "submit": submit(args, result); break;
                case "status": result.success(status(target(args))); break;
                case "close": close(target(args), result); break;
                case "trimCache": trim(target(args), args, result); break;
                case "trimCacheStatus": result.success(trimStatus(target(args), args)); break;
                default: result.notImplemented();
            }
        } catch (Failure error) {
            result.error(error.code, error.getMessage(), null);
        } catch (RuntimeException | LinkageError | OutOfMemoryError error) {
            result.error("backendUnavailable", "The Android GPU operation could not complete.", null);
        }
    }
    private void create(Map<?, ?> args, MethodChannel.Result result) {
        Object path = args.get("libraryPath");
        if (!(path instanceof String) || ((String) path).isEmpty() || ((String) path).length() > 4096) {
            throw new Failure("invalidArgument", "A Native module identity is required.");
        }
        retryRetirements();
        synchronized (CREDITS) {
            if (registrationCredits >= MAX_TARGETS) throw new Failure("backpressure", "GPU owners are still live or retiring.");
            registrationCredits++;
        }
        final TextureRegistry.SurfaceProducer producer;
        try { producer = textures.createSurfaceProducer(TextureRegistry.SurfaceLifecycle.resetInBackground); }
        catch (RuntimeException | OutOfMemoryError error) { refundRegistration(); throw error; }
        long generation = NEXT_DEVICE.getAndIncrement();
        if (generation <= 0) {
            producer.release(); refundRegistration(); throw new Failure("backpressure", "Device identities exhausted.");
        }
        final Target target;
        try { target = new Target(producer, generation); }
        catch (RuntimeException | OutOfMemoryError error) { producer.release(); refundRegistration(); throw error; }
        try {
            producer.setSize(1, 1);
            producer.setCallback(new TextureRegistry.SurfaceProducer.Callback() {
                @Override public void onSurfaceCleanup() { onMain(() -> changed(target, false)); }
                @Override public void onSurfaceAvailable() { onMain(() -> changed(target, true)); }
            });
            if (targets.containsKey(target.id)) throw new Failure("backpressure", "A texture identity is already retained.");
            targets.put(target.id, target);
            Iterator<Target> iterator = targets.values().iterator();
            while (targets.size() > MAX_TARGETS + MAX_TOMBSTONES && iterator.hasNext()) {
                if (iterator.next().cleanupComplete) iterator.remove();
            }
        } catch (RuntimeException | OutOfMemoryError error) {
            producer.release(); target.creditHeld = false; refundRegistration();
            throw error;
        }
        renderer.post(() -> {
            try {
                target.api = factory.create((String) path, target.device);
                synchronized (target) {
                    target.diagnostics = target.api.info();
                    target.initialized = true;
                }
            } catch (RuntimeException | LinkageError | OutOfMemoryError error) { fail(target, error); }
        });
        result.success(status(target));
    }
    private void changed(Target target, boolean available) {
        synchronized (target) {
            if (target.closing) return;
            target.available = available;
            target.epoch++;
            target.surfaceRetries = 0;
            target.hasFrame = false;
            if (target.pending != null && target.pending.result != null) {
                reject(target.pending, "notReady", "The Android Surface changed before acceptance.");
            }
            target.pending = null;
        }
        notifyReady(target);
        if (!available) {
            renderer.post(() -> {
                if (target.api != null && !target.ownerFinished) {
                    try { target.api.attach(null, 1, 1); }
                    catch (RuntimeException | LinkageError | OutOfMemoryError error) { fail(target, error); }
                    target.windowEpoch = -1;
                }
            });
        } else {
            enqueueReplay(target);
        }
    }
    private void enqueueReplay(Target target) {
        Frame latest;
        long epoch;
        synchronized (target) {
            if (target.closing || !target.available || target.pending != null || target.latest == null) return;
            latest = target.latest;
            epoch = target.epoch;
        }
        final Surface surface;
        try { surface = target.producer.getSurface(); }
        catch (RuntimeException | LinkageError | OutOfMemoryError error) { fail(target, error); return; }
        if (surface == null || !surface.isValid()) {
            retrySurface(target, latest, epoch);
            return;
        }
        synchronized (target) {
            if (target.closing || !target.available || target.pending != null || target.latest != latest || target.epoch != epoch) return;
            target.pending = latest.replay(surface, target.epoch);
            schedule(target);
        }
    }
    private void retrySurface(Target target, Frame original, long epoch) {
        synchronized (target) {
            if (target.closing || !target.available || target.epoch != epoch ||
                    target.latest != original || target.pending != null) return;
            target.hasFrame = false;
            if (target.surfaceRetries >= MAX_SURFACE_RETRIES) {
                fail(target, new Failure("targetUnavailable", "The Android GPU Surface did not become ready."));
                return;
            }
            // A resized Surface can reject EGL attachment before its new
            // buffers are ready, without another Flutter lifecycle callback.
            long delayMillis = 16L << (2 * target.surfaceRetries++);
            main.postDelayed(() -> {
                synchronized (target) {
                    if (target.epoch != epoch || target.latest != original || target.hasFrame) return;
                }
                enqueueReplay(target);
            }, delayMillis);
        }
        notifyReady(target);
    }
    private void submit(Map<?, ?> args, MethodChannel.Result result) {
        Target target = target(args);
        Frame frame = new Frame(args, result);
        if (((Number) frame.stamp.get("deviceGeneration")).longValue() != target.device) {
            throw new Failure("contextChanged", "The GPU device generation changed.");
        }
        synchronized (target) {
            if (target.closing) throw new Failure("closing", "The GPU owner is closing.");
            if (target.pending != null && target.pending.result != null) {
                throw new Failure("backpressure", "One GPU submission is already pending.");
            }
            if (!target.available) throw new Failure("notReady", "The Android Surface is unavailable.");
        }
        if (target.width != frame.width || target.height != frame.height) {
            target.producer.setSize(frame.width, frame.height);
            synchronized (target) {
                target.width = frame.width; target.height = frame.height;
                target.epoch++; target.hasFrame = false;
            }
        }
        Surface surface = target.producer.getSurface();
        if (surface == null || !surface.isValid()) throw new Failure("notReady", "The Surface is not ready.");
        synchronized (target) {
            if (target.closing || !target.available) throw new Failure("notReady", "The Surface changed.");
            frame.surface = surface; frame.epoch = target.epoch;
            target.pending = frame;
            schedule(target);
        }
    }
    private void schedule(Target target) {
        if (!target.draining) { target.draining = true; renderer.post(() -> drain(target)); }
    }
    private void drain(Target target) {
        while (true) {
            Frame frame;
            synchronized (target) {
                frame = target.pending; target.pending = null;
                if (frame == null) { target.draining = false; return; }
            }
            try {
                synchronized (target) {
                    if (target.closing || !target.available || target.epoch != frame.epoch) {
                        reject(frame, "notReady", "The Surface changed before acceptance.");
                        continue;
                    }
                }
                if (target.api == null) throw new Failure("backendUnavailable", "The GLES owner is unavailable.");
                for (long id : frame.ids) {
                    Map<?, ?> info = arguments(target.api.metadata(map("op", "snapshotInfo", "snapshot", id)).get("info"));
                    if (!"screen".equals(info.get("profile")) || !Boolean.TRUE.equals(info.get("current"))) {
                        throw new Failure("staleFrame", "A current screen snapshot is required.");
                    }
                    Map<String, Object> checked = target.api.metadata(map("op", "snapshotCheck", "snapshot", id, "stamp", frame.stamp));
                    if (!Boolean.TRUE.equals(checked.get("current"))) throw new Failure("staleFrame", "The snapshot stamp is stale.");
                }
                if (!frame.replay) {
                    Frame previous;
                    synchronized (target) {
                        if (target.closing || target.epoch != frame.epoch) {
                            reject(frame, "notReady", "The Surface changed before ownership transfer.");
                            continue;
                        }
                        if (target.latest != null && integer(frame.stamp, "viewGeneration", false) <=
                                integer(target.latest.stamp, "viewGeneration", false)) {
                            throw new Failure("staleFrame", "The view generation must advance.");
                        }
                        previous = target.latest;
                        target.latest = frame;
                        target.surfaceRetries = 0;
                        target.accepted++;
                        frame.serial = target.accepted;
                        target.errorCode = target.error = "";
                        target.owned.addAll(frame.ids);
                    }
                    // Once committed, every path owns the snapshots, including a
                    // draw failure or a close that precedes the asynchronous ACK.
                    Map<String, Object> receipt = status(target);
                    receipt.put("accepted", true);
                    reply(frame, receipt);
                    if (previous != null) releaseExcept(target, previous.ids, frame.ids);
                }
                synchronized (target) {
                    if (target.closing || !target.available || target.epoch != frame.epoch) continue;
                }
                if (target.windowEpoch != frame.epoch) {
                    target.api.attach(frame.surface, frame.width, frame.height);
                    target.windowEpoch = frame.epoch;
                }
                Map<String, Object> rendered = target.api.render(frame);
                Map<?, ?> gpuFrame = arguments(rendered.get("frame"));
                frame.verifyRenderedStamp(target.api, fullStamp(gpuFrame.get("stamp")));
                long readbacks = integer(gpuFrame, "wholeFrameReadbacks", true);
                long uploads = integer(gpuFrame, "wholeFrameCpuUploads", true);
                if (!"openGlGanesh".equals(gpuFrame.get("backend")) || readbacks != 0 || uploads != 0) {
                    throw new Failure("backendUnavailable", "Native did not confirm a GPU-only replay.");
                }
                synchronized (target) {
                    if (target.closing || !target.available || target.epoch != frame.epoch) continue;
                }
                long swapStarted = System.nanoTime();
                target.api.swap();
                long swapMicros = (System.nanoTime() - swapStarted) / 1000;
                synchronized (target) {
                    if (!target.closing && target.available && target.epoch == frame.epoch && target.latest == (frame.replay ? frame.original : frame)) {
                        target.hasFrame = true;
                        target.rendered = frame.serial;
                        target.renderedStamp = frame.stamp;
                        target.frames++;
                        target.readbacks = readbacks; target.cpuUploads = uploads;
                        target.replayMicros = optionalMicros(gpuFrame.get("replayMicros"));
                        target.flushSubmitMicros = optionalMicros(gpuFrame.get("flushSubmitMicros"));
                        target.swapMicros = swapMicros;
                        target.backend = (String) gpuFrame.get("backend");
                        target.diagnostics = argumentsCopy(rendered.get("info"));
                    }
                }
                notifyReady(target);
            } catch (RuntimeException | LinkageError | OutOfMemoryError caught) {
                Throwable error = caught;
                if (!frame.replied && frame.result != null) {
                    if (error instanceof Failure && "invalidHandle".equals(code(error))) {
                        error = new Failure("staleFrame", "The snapshot handle is no longer current.");
                    }
                    Map<String, Object> rejected = status(target);
                    rejected.put("accepted", false);
                    rejected.put("errorCode", code(error)); rejected.put("message", message(error));
                    reply(frame, rejected);
                }
                // Stale input cannot be published, but a later accepted batch
                // can replace it without turning a normal edit into device loss.
                if (!"staleFrame".equals(code(error)) && !"stalePresentation".equals(code(error))) {
                    if ("notReady".equals(code(error))) {
                        target.windowEpoch = -1;
                        retrySurface(target, frame.replay ? frame.original : frame, frame.epoch);
                    } else fail(target, error);
                }
            }
        }
    }
    private void releaseExcept(Target target, Set<Long> ids, Set<Long> retained) {
        for (long id : ids) {
            if (retained.contains(id) || !target.owned.contains(id)) continue;
            target.api.metadata(map("op", "snapshotRelease", "snapshot", id));
            target.owned.remove(id);
        }
    }
    private static void refundRegistration() {
        synchronized (CREDITS) { registrationCredits--; }
    }
    private static final class Retirement {
        final NativeApi metadata;
        final Set<Long> ids;
        volatile boolean complete;
        Retirement(NativeApi metadata, Set<Long> ids) { this.metadata = metadata; this.ids = ids; }
    }
    private static void retryRetirements() {
        // P89 metadata is process-wide. No EGL calls or engine references are
        // retained here, and each failed batch continues to consume a credit.
        synchronized (CREDITS) {
            Iterator<Retirement> batches = RETIREMENTS.iterator();
            while (batches.hasNext()) {
                Retirement batch = batches.next();
                Iterator<Long> ids = batch.ids.iterator();
                while (ids.hasNext()) {
                    long id = ids.next();
                    try { batch.metadata.metadata(map("op", "snapshotRelease", "snapshot", id)); ids.remove(); }
                    catch (RuntimeException | LinkageError | OutOfMemoryError error) { /* Keep its ownership and credit. */ }
                }
                if (batch.ids.isEmpty()) { batch.complete = true; batches.remove(); registrationCredits--; }
            }
        }
    }
    private void close(Target target, MethodChannel.Result result) {
        synchronized (target) {
            if (target.cleanupComplete) { if (result != null) result.success(status(target)); return; }
            if (result != null) target.closeWaiters.add(result);
            if (target.cleanupRunning) return;
            target.cleanupRunning = true;
            target.closing = true; target.hasFrame = false; target.epoch++;
            if (target.pending != null) reject(target.pending, "closing", "The GPU owner closed before acceptance.");
            target.pending = null;
        }
        renderer.post(() -> {
            if (target.api != null) {
                // One failed metadata release must not prevent GL/Surface
                // teardown or strand the EGL owner when its thread exits.
                for (long id : new HashSet<>(target.owned)) {
                    try {
                        target.api.metadata(map("op", "snapshotRelease", "snapshot", id));
                        target.owned.remove(id);
                    } catch (RuntimeException | LinkageError | OutOfMemoryError error) { fail(target, error); }
                }
                if (!target.ownerFinished) {
                    try { target.api.close(); synchronized (target) { target.ownerFinished = true; } }
                    catch (RuntimeException | LinkageError | OutOfMemoryError error) { fail(target, error); }
                }
            } else synchronized (target) { target.ownerFinished = true; }
            main.post(() -> {
                if (target.ownerFinished && target.registered) {
                    try { target.producer.release(); synchronized (target) { target.registered = false; } }
                    catch (RuntimeException | LinkageError | OutOfMemoryError error) { fail(target, error); }
                }
                List<MethodChannel.Result> waiters;
                synchronized (target) {
                    target.cleanupComplete = target.ownerFinished && !target.registered && target.owned.isEmpty();
                    if (target.cleanupComplete) {
                        target.api = null;
                        if (target.creditHeld) { target.creditHeld = false; refundRegistration(); }
                    } else if (!attached && target.ownerFinished && !target.registered && target.api != null) {
                        // Preserve only the process metadata interface and IDs;
                        // no SurfaceProducer, engine, thread, or GL object leaks.
                        target.retirement = new Retirement(target.api, new HashSet<>(target.owned));
                        synchronized (CREDITS) { RETIREMENTS.add(target.retirement); }
                        target.owned.clear(); target.api = null; target.creditHeld = false;
                    }
                    target.cleanupRunning = false;
                    waiters = new ArrayList<>(target.closeWaiters); target.closeWaiters.clear();
                }
                for (MethodChannel.Result waiter : waiters) waiter.success(status(target));
            });
        });
    }
    private void trim(Target target, Map<?, ?> args, MethodChannel.Result result) {
        long request = integer(args, "requestId", false), generation = integer(args, "deviceGeneration", false);
        long bytes = args.containsKey("targetBytes") ? integer(args, "targetBytes", true) : 0;
        if (generation != target.device || bytes > 128L * 1024 * 1024) throw new Failure("contextChanged", "Invalid trim identity or budget.");
        synchronized (target) {
            if (target.closing) throw new Failure("closing", "The GPU owner is closing.");
            if (target.trimPending) throw new Failure("backpressure", "A cache trim is pending.");
            target.trimRequest = request; target.trimBytes = bytes; target.trimPending = true;
        }
        renderer.post(() -> {
            try {
                Map<String, Object> receipt = target.api.trim(map("op", "trimCache", "contextId", 0, "deviceGeneration", target.device, "targetBytes", bytes));
                synchronized (target) { target.trimReceipt = receipt; target.trimPending = false; }
                main.post(() -> result.success(trimStatus(target, args)));
            } catch (RuntimeException | LinkageError | OutOfMemoryError error) {
                synchronized (target) { target.trimPending = false; }
                main.post(() -> result.error(code(error), message(error), null));
            }
        });
    }
    private Map<String, Object> trimStatus(Target target, Map<?, ?> args) {
        synchronized (target) {
            if (integer(args, "requestId", false) != target.trimRequest || integer(args, "deviceGeneration", false) != target.device) {
                throw new Failure("contextChanged", "The cache trim request changed.");
            }
            Map<String, Object> reply = new HashMap<>(target.trimReceipt);
            reply.putAll(map("textureId", target.id, "deviceGeneration", target.device, "requestId", target.trimRequest,
                    "targetBytes", target.trimBytes, "pending", target.trimPending, "scope", "managedGpuTargets"));
            reply.putIfAbsent("before", 0L); reply.putIfAbsent("after", 0L); reply.putIfAbsent("trimmed", 0L);
            reply.putIfAbsent("busy", false); reply.putIfAbsent("reason", "");
            return reply;
        }
    }
    private static Map<String, Object> status(Target target) {
        synchronized (target) {
            boolean cleaned = target.cleanupComplete || (target.retirement != null && target.retirement.complete);
            Map<String, Object> result = map("textureId", target.id, "deviceGeneration", target.device,
                    "ready", target.initialized && target.available && !target.closing && target.errorCode.isEmpty(),
                    "hasFrame", target.hasFrame, "registered", target.registered, "closing", target.closing,
                    "closed", cleaned, "ownerFinished", target.ownerFinished,
                    "cleanupComplete", cleaned, "acceptedSerial", target.accepted,
                    "renderedSerial", target.rendered, "framesSubmitted", target.frames,
                    "producerReadyEvents", true, "errorCode", target.errorCode, "message", target.error);
            // ImageReader producers retain the sampled image when Flutter's
            // TextureLayer is frozen. A legacy SurfaceTexture may latch a dirty buffer.
            result.put("frameFreezeSupported", target.producer instanceof TextureRegistry.ImageConsumer);
            if (target.latest != null) {
                result.put("acceptedStamp", target.latest.stamp);
                result.put("acceptedSnapshots", new ArrayList<>(target.latest.ids));
            }
            if (target.renderedStamp != null) result.put("renderedStamp", target.renderedStamp);
            Object device = target.diagnostics.get("device");
            if (device instanceof Map) {
                Map<?, ?> driver = (Map<?, ?>) device;
                result.put("glVendor", driver.get("vendor")); result.put("glRenderer", driver.get("renderer"));
                result.put("glVersion", driver.get("version")); result.put("softwareRenderer", driver.get("softwareRenderer"));
                result.put("hardwareAccelerationVerified", driver.get("hardwareAccelerationVerified"));
            }
            result.put("backend", target.backend);
            if (target.readbacks != null) result.put("wholeFrameReadbacks", target.readbacks);
            if (target.cpuUploads != null) result.put("wholeFrameCpuUploads", target.cpuUploads);
            if (target.replayMicros != null) result.put("replayMicros", target.replayMicros);
            if (target.flushSubmitMicros != null) result.put("flushSubmitMicros", target.flushSubmitMicros);
            if (target.swapMicros != null) result.put("eglSwapMicros", target.swapMicros);
            result.put("nativeGpuActive", target.hasFrame && !target.closing && target.errorCode.isEmpty());
            return result;
        }
    }
    private void fail(Target target, Throwable error) {
        synchronized (target) {
            target.errorCode = code(error); target.error = message(error);
        }
        notifyReady(target);
    }
    private void reply(Frame frame, Map<String, Object> value) {
        if (frame.result == null || frame.replied) return;
        frame.replied = true;
        main.post(() -> frame.result.success(value));
    }
    private void reject(Frame frame, String code, String message) {
        if (frame.result == null || frame.replied) return;
        frame.replied = true;
        main.post(() -> frame.result.error(code, message, null));
    }
    private void onMain(Runnable action) {
        if (Looper.myLooper() == Looper.getMainLooper()) action.run(); else main.post(action);
    }
    private Target target(Map<?, ?> args) {
        long id = integer(args, "textureId", true);
        Target target = targets.get(id);
        if (target == null) throw new Failure("closed", "The GPU texture is no longer retained.");
        return target;
    }
    private static String code(Throwable error) {
        return error instanceof Failure ? ((Failure) error).code : error instanceof LinkageError ? "unsupported" : "backendUnavailable";
    }
    private static String message(Throwable error) {
        String value = error.getMessage();
        return value == null ? "The GPU operation failed." : value.substring(0, Math.min(value.length(), 2048));
    }
    private static Long optionalMicros(Object value) {
        if (!(value instanceof Integer || value instanceof Long)) return null;
        long micros = ((Number) value).longValue();
        return micros < 0 ? null : micros;
    }
    private static Map<?, ?> arguments(Object value) {
        if (!(value instanceof Map)) throw new Failure("invalidArgument", "A GPU argument map is required.");
        return (Map<?, ?>) value;
    }
    private static Map<String, Object> argumentsCopy(Object value) {
        Map<String, Object> copy = new HashMap<>();
        for (Map.Entry<?, ?> entry : arguments(value).entrySet()) {
            if (!(entry.getKey() instanceof String)) throw new Failure("invalidArgument", "Invalid GPU map key.");
            copy.put((String) entry.getKey(), entry.getValue());
        }
        return copy;
    }
    private static long integer(Map<?, ?> args, String key, boolean zero) {
        Object value = args.get(key);
        if (!(value instanceof Integer || value instanceof Long) || ((Number) value).longValue() < (zero ? 0 : 1)) {
            throw new Failure("invalidArgument", "Invalid GPU integer: " + key);
        }
        return ((Number) value).longValue();
    }
    private static double real(Map<?, ?> args, String key, double limit, boolean positive) {
        Object value = args.get(key);
        if (!(value instanceof Number)) throw new Failure("invalidArgument", "Invalid GPU coordinate.");
        double number = ((Number) value).doubleValue();
        if (!Double.isFinite(number) || Math.abs(number) > limit || (positive && number <= 0)) {
            throw new Failure("invalidArgument", "GPU coordinate exceeds its bound.");
        }
        return number;
    }
    private static final String[] STAMP_IDENTIFIERS = {
        "documentId", "revision", "fontGeneration", "viewGeneration", "deviceGeneration"
    };
    private static Map<String, Object> fullStamp(Object value) {
        Map<?, ?> source = arguments(value);
        Map<String, Object> full = new HashMap<>();
        for (String key : STAMP_IDENTIFIERS) {
            full.put(key, integer(source, key, key.equals("revision") || key.equals("fontGeneration")));
        }
        full.put("deviceScale", real(source, "deviceScale", 16, true));
        return Collections.unmodifiableMap(full);
    }
    private static Map<String, Object> map(Object... pairs) {
        Map<String, Object> result = new HashMap<>();
        for (int index = 0; index < pairs.length; index += 2) result.put((String) pairs[index], pairs[index + 1]);
        return result;
    }
    static final class Frame {
        final int width, height;
        final long clear;
        final Map<String, Object> stamp;
        final List<Map<String, Object>> placements;
        final Set<Long> ids;
        final MethodChannel.Result result;
        Surface surface;
        long epoch, serial;
        boolean replied, replay;
        Frame original;
        Frame(Map<?, ?> args, MethodChannel.Result result) {
            long w = integer(args, "width", false), h = integer(args, "height", false);
            if (w > 4096 || h > 4096 || w * h > MAX_PIXELS) throw new Failure("targetTooLarge", "The GPU viewport exceeds 32 MiB.");
            width = (int) w; height = (int) h; clear = integer(args, "clearColor", true);
            if (clear > 0xffffffffL) throw new Failure("invalidArgument", "Invalid clear color.");
            stamp = fullStamp(args.get("stamp"));
            Object raw = args.get("placements");
            if (!(raw instanceof List) || ((List<?>) raw).isEmpty() || ((List<?>) raw).size() > MAX_PAGES) {
                throw new Failure("invalidArgument", "One to four page snapshots are required.");
            }
            List<Map<String, Object>> pages = new ArrayList<>();
            Set<Long> snapshots = new HashSet<>();
            for (Object item : (List<?>) raw) {
                Map<?, ?> page = arguments(item);
                long id = integer(page, "snapshot", false), color = integer(page, "backgroundColor", true);
                if (color > 0xffffffffL) throw new Failure("invalidArgument", "Invalid page color.");
                snapshots.add(id);
                pages.add(Collections.unmodifiableMap(map("snapshot", id, "scale", real(page, "scale", 16, true),
                        "originX", real(page, "originX", 16777216, false), "originY", real(page, "originY", 16777216, false),
                        "backgroundColor", color)));
            }
            ids = Collections.unmodifiableSet(snapshots); placements = Collections.unmodifiableList(pages); this.result = result;
        }
        private Frame(Frame source, Surface surface, long epoch) {
            width = source.width; height = source.height; clear = source.clear; stamp = source.stamp;
            placements = source.placements; ids = source.ids; result = null;
            this.surface = surface; this.epoch = epoch; serial = source.serial; replay = true; original = source;
        }
        void verifyRenderedStamp(NativeApi api, Map<String, Object> rendered) {
            if (stamp.equals(rendered)) return;
            for (String key : STAMP_IDENTIFIERS) {
                if (!stamp.get(key).equals(rendered.get(key))) {
                    throw new Failure("backendUnavailable", "The Native GPU frame stamp changed.");
                }
            }
            // Older Native JSON readers can round a fractional deviceScale to
            // the adjacent binary64 value. Ask Native to confirm that spelling
            // against every snapshot already checked with the submitted stamp.
            double expected = (Double) stamp.get("deviceScale");
            double returned = (Double) rendered.get("deviceScale");
            if (returned != Math.nextDown(expected) && returned != Math.nextUp(expected)) {
                throw new Failure("backendUnavailable", "The Native GPU frame scale changed.");
            }
            for (long id : ids) {
                Map<String, Object> check = api.metadata(map("op", "snapshotCheck", "snapshot", id, "stamp", rendered));
                if (!Boolean.TRUE.equals(check.get("current"))) {
                    throw new Failure("staleFrame", "The rendered snapshot is no longer current.");
                }
            }
        }
        Frame replay(Surface surface, long epoch) { return new Frame(this, surface, epoch); }
    }
    private static final class Target {
        final TextureRegistry.SurfaceProducer producer;
        final long id, device;
        final Set<Long> owned = new HashSet<>();
        final List<MethodChannel.Result> closeWaiters = new ArrayList<>();
        NativeApi api;
        Frame pending, latest;
        boolean initialized, draining, hasFrame, closing, ownerFinished, cleanupComplete, cleanupRunning;
        boolean registered = true, available = true, trimPending, creditHeld = true, noticePending;
        Retirement retirement;
        int width = 1, height = 1, surfaceRetries;
        long epoch = 1, windowEpoch = -1, accepted, rendered, frames, trimRequest, trimBytes;
        String errorCode = "", error = "", backend = "";
        Long readbacks, cpuUploads;
        Long replayMicros, flushSubmitMicros, swapMicros;
        Map<String, Object> renderedStamp, diagnostics = Collections.emptyMap(), trimReceipt = Collections.emptyMap();
        Target(TextureRegistry.SurfaceProducer producer, long device) {
            this.producer = producer; id = producer.id(); this.device = device;
        }
    }

    private static native byte[] nativeCreate(String path, long generation);
    private static native byte[] nativeAttach(long handle, Surface surface, int width, int height);
    private static native byte[] nativeRequest(long handle, String json, boolean metadata);
    private static native byte[] nativeMetadata(String libraryPath, String json);
    private static native byte[] nativeSwap(long handle);
    private static native boolean nativeClose(long handle);
    private static final class JniApi implements NativeApi {
        private long handle, context, generation;
        private int stencil;
        private final Map<String, Object> initial;
        private final String libraryPath;
        JniApi(String path, long generation) {
            libraryPath = path;
            Map<String, Object> result = decode(nativeCreate(path, generation));
            handle = integer(result, "handle", false); context = integer(result, "contextId", false);
            stencil = (int) integer(result, "stencilBits", true); this.generation = generation;
            initial = argumentsCopy(arguments(result.get("native")).get("info"));
        }
        @Override public Map<String, Object> info() { return initial; }
        @Override public void attach(Surface surface, int width, int height) { decode(nativeAttach(handle, surface, width, height)); }
        @Override public Map<String, Object> metadata(Map<String, Object> request) {
            return decode(nativeMetadata(libraryPath, new JSONObject(request).toString()));
        }
        @Override public Map<String, Object> render(Frame frame) {
            return call(map("op", "render", "stamp", frame.stamp, "placements", frame.placements, "clearColor", frame.clear,
                    "target", map("contextId", context, "deviceGeneration", generation, "fbo", 0,
                            "width", frame.width, "height", frame.height, "format", "rgba8", "origin", "bottomLeft",
                            "sampleCount", 0, "stencilBits", stencil)), false);
        }
        @Override public void swap() { decode(nativeSwap(handle)); }
        @Override public Map<String, Object> trim(Map<String, Object> request) {
            Map<String, Object> command = new HashMap<>(request); command.put("contextId", context);
            return call(command, false);
        }
        @Override public void close() {
            if (handle != 0 && !nativeClose(handle)) throw new Failure("backendUnavailable", "The EGL owner did not close.");
            handle = 0;
        }
        private Map<String, Object> call(Map<String, Object> request, boolean metadata) {
            return decode(nativeRequest(handle, new JSONObject(request).toString(), metadata));
        }
        private static Map<String, Object> decode(byte[] bytes) {
            if (bytes == null || bytes.length > 128 * 1024) throw new Failure("backendUnavailable", "Invalid JNI result.");
            try {
                Map<String, Object> result = object(new JSONObject(new String(bytes, StandardCharsets.UTF_8)));
                if (!Boolean.TRUE.equals(result.get("ok"))) {
                    Object code = result.get("code"), error = result.get("error");
                    throw new Failure(code instanceof String ? (String) code : "backendUnavailable",
                            error instanceof String ? (String) error : "Native GPU request failed.");
                }
                return result;
            } catch (JSONException error) { throw new Failure("backendUnavailable", "Invalid Native GPU JSON."); }
        }
        private static Map<String, Object> object(JSONObject value) throws JSONException {
            Map<String, Object> result = new HashMap<>();
            Iterator<String> keys = value.keys();
            while (keys.hasNext()) { String key = keys.next(); result.put(key, value(value.get(key))); }
            return result;
        }
        private static Object value(Object value) throws JSONException {
            if (value == JSONObject.NULL) return null;
            if (value instanceof JSONObject) return object((JSONObject) value);
            if (value instanceof JSONArray) {
                List<Object> result = new ArrayList<>(); JSONArray list = (JSONArray) value;
                for (int index = 0; index < list.length(); ++index) result.add(value(list.get(index)));
                return result;
            }
            return value;
        }
    }
}
