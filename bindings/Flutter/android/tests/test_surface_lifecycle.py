#!/usr/bin/env python3
"""Exercise the production Java queue against deterministic Android/Flutter fakes.

The actual Android and Flutter jars are checked separately by the APK build.
These fakes cover scheduling and ownership, without claiming device rendering.
"""
import pathlib
import subprocess
import tempfile
import textwrap
import unittest

ANDROID = {
    "android/os/Looper.java": """
        package android.os;
        import java.util.*;
        public final class Looper {
            public static final Looper MAIN = new Looper();
            public static final List<Looper> ALL = new ArrayList<>();
            public final ArrayDeque<Runnable> queue = new ArrayDeque<>();
            public static Looper getMainLooper() { return MAIN; }
            public static Looper myLooper() { return MAIN; }
            public static void drainMain() { drain(MAIN); }
            public static void drainBackground() {
                for (Looper loop : ALL) drain(loop);
            }
            static void drain(Looper loop) {
                while (!loop.queue.isEmpty()) loop.queue.remove().run();
            }
        }
    """,
    "android/os/Handler.java": """
        package android.os;
        public final class Handler {
            private final Looper loop;
            public Handler(Looper loop) { this.loop = loop; }
            public boolean post(Runnable action) { loop.queue.add(action); return true; }
            public boolean postDelayed(Runnable action, long delay) { return post(action); }
        }
    """,
    "android/os/HandlerThread.java": """
        package android.os;
        public final class HandlerThread {
            private final Looper loop = new Looper();
            public HandlerThread(String name) { Looper.ALL.add(loop); }
            public void start() {}
            public Looper getLooper() { return loop; }
            public boolean quitSafely() { return true; }
        }
    """,
    "android/graphics/Bitmap.java": """
        package android.graphics;
        public class Bitmap {
            public int getWidth() { return 20; }
            public int getHeight() { return 20; }
            public int getAllocationByteCount() { return 1600; }
            public boolean isRecycled() { return false; }
        }
    """,
    "android/graphics/Canvas.java": """
        package android.graphics;
        public class Canvas {
            public void drawColor(int color, PorterDuff.Mode mode) {}
            public void drawRect(RectF rect, Paint paint) {}
            public int save() { return 1; }
            public boolean clipRect(RectF rect) { return true; }
            public void drawBitmap(Bitmap bitmap, Rect source, RectF bounds, Paint paint) {}
            public void restoreToCount(int saved) {}
        }
    """,
    "android/graphics/Color.java": """
        package android.graphics;
        public final class Color { public static final int WHITE = -1; }
    """,
    "android/graphics/Paint.java": """
        package android.graphics;
        public class Paint {
            public static final int FILTER_BITMAP_FLAG = 2, DITHER_FLAG = 4;
            public Paint(int flags) {}
            public void setColor(int color) {}
        }
    """,
    "android/graphics/PorterDuff.java": """
        package android.graphics;
        public final class PorterDuff { public enum Mode { SRC } }
    """,
    "android/graphics/Rect.java": """
        package android.graphics;
        public class Rect { public Rect(int l, int t, int r, int b) {} }
    """,
    "android/graphics/RectF.java": """
        package android.graphics;
        public class RectF {
            private final float l, t, r, b;
            public RectF(float l, float t, float r, float b) {
                this.l = l; this.t = t; this.r = r; this.b = b;
            }
            public boolean isEmpty() { return l >= r || t >= b; }
        }
    """,
    "android/view/Surface.java": """
        package android.view;
        import android.graphics.*;
        public final class Surface {
            public int hardware, software, posts;
            public boolean failHardware, failAll;
            public Runnable beforePost;
            public boolean isValid() { return true; }
            public Canvas lockHardwareCanvas() {
                hardware++;
                if (failHardware || failAll) throw new IllegalStateException();
                return new Canvas();
            }
            public Canvas lockCanvas(Rect dirty) {
                software++;
                if (failAll) throw new IllegalStateException();
                return new Canvas();
            }
            public void unlockCanvasAndPost(Canvas canvas) {
                posts++;
                Runnable action = beforePost;
                beforePost = null;
                if (action != null) action.run();
            }
        }
    """,
}
JSON = {
    "org/json/JSONException.java": """
        package org.json;
        public class JSONException extends Exception {
            private static final long serialVersionUID = 1L;
        }
    """,
    "org/json/JSONObject.java": """
        package org.json;
        import java.util.*;
        public class JSONObject {
            public static final Object NULL = new Object();
            public JSONObject(Map<?, ?> map) {}
            public JSONObject(String value) throws JSONException { throw new JSONException(); }
            public Iterator<String> keys() { return Collections.emptyIterator(); }
            public Object get(String key) throws JSONException { throw new JSONException(); }
            public String toString() { return "{}"; }
        }
    """,
    "org/json/JSONArray.java": """
        package org.json;
        public class JSONArray {
            public int length() { return 0; }
            public Object get(int i) throws JSONException { throw new JSONException(); }
        }
    """,
}
FLUTTER = {
    "io/flutter/plugin/common/MethodCall.java": """
        package io.flutter.plugin.common;
        public class MethodCall {
            public final String method;
            public final Object arguments;
            public MethodCall(String method, Object args) { this.method = method; arguments = args; }
        }
    """,
    "io/flutter/plugin/common/MethodChannel.java": """
        package io.flutter.plugin.common;
        import java.util.*;
        public class MethodChannel {
            public static final List<Map<?, ?>> EVENTS = new ArrayList<>();
            public MethodChannel(Object messenger, String name) {}
            public interface MethodCallHandler { void onMethodCall(MethodCall call, Result result); }
            public interface Result {
                void success(Object value);
                void error(String code, String message, Object details);
                void notImplemented();
            }
            public void setMethodCallHandler(MethodCallHandler handler) {}
            public void invokeMethod(String method, Object args) { EVENTS.add((Map<?, ?>) args); }
        }
    """,
    "io/flutter/plugin/common/EventChannel.java": """
        package io.flutter.plugin.common;
        public final class EventChannel {
            public EventChannel(Object messenger, String name) {}
            public interface EventSink {
                void success(Object value);
                void error(String code, String message, Object details);
                void endOfStream();
            }
            public interface StreamHandler {
                void onListen(Object args, EventSink sink);
                void onCancel(Object args);
            }
            public void setStreamHandler(StreamHandler handler) {}
        }
    """,
    "io/flutter/view/TextureRegistry.java": """
        package io.flutter.view;
        import android.view.Surface;
        public interface TextureRegistry {
            enum SurfaceLifecycle { resetInBackground }
            SurfaceProducer createSurfaceProducer(SurfaceLifecycle lifecycle);
            interface ImageConsumer {}
            interface SurfaceProducer {
                long id();
                void setSize(int width, int height);
                void setCallback(Callback callback);
                Surface getSurface();
                void release();
                interface Callback {
                    void onSurfaceAvailable();
                    void onSurfaceCleanup();
                }
            }
        }
    """,
    "io/flutter/embedding/engine/plugins/FlutterPlugin.java": """
        package io.flutter.embedding.engine.plugins;
        import io.flutter.view.TextureRegistry;
        public interface FlutterPlugin {
            void onAttachedToEngine(FlutterPluginBinding binding);
            void onDetachedFromEngine(FlutterPluginBinding binding);
            class FlutterPluginBinding {
                private final TextureRegistry textures;
                public FlutterPluginBinding(TextureRegistry textures) { this.textures = textures; }
                public TextureRegistry getTextureRegistry() { return textures; }
                public Object getBinaryMessenger() { return this; }
            }
        }
    """,
}
HARNESS = r"""
package kr.rhwp.raster;
import android.os.Looper;
import android.view.Surface;
import io.flutter.embedding.engine.plugins.FlutterPlugin.FlutterPluginBinding;
import io.flutter.plugin.common.*;
import io.flutter.view.TextureRegistry;
import java.util.*;

public final class SurfaceLifecycleHarness {
    private static final class Answer implements MethodChannel.Result {
        Object value;
        String error;
        int count;
        public void success(Object reply) { value = reply; count++; }
        public void error(String code, String message, Object details) { error = code; count++; }
        public void notImplemented() { error = "notImplemented"; count++; }
        boolean posted() { return value instanceof Map && Boolean.TRUE.equals(((Map<?, ?>)value).get("posted")); }
    }
    private static final class Producer implements TextureRegistry.SurfaceProducer {
        final Surface surface = new Surface();
        Callback callback;
        boolean released;
        public long id() { return 0; }
        public void setSize(int width, int height) {}
        public void setCallback(Callback callback) { this.callback = callback; }
        public Surface getSurface() { return surface; }
        public void release() { released = true; }
    }
    private static final class Registry implements TextureRegistry {
        final Producer producer = new Producer();
        public SurfaceProducer createSurfaceProducer(SurfaceLifecycle lifecycle) { return producer; }
    }
    static RhwpRasterPlugin plugin;
    static Registry registry;
    static FlutterPluginBinding binding;
    static void check(boolean value, String message) { if (!value) throw new AssertionError(message); }
    static Answer call(String method, Map<String,Object> args) {
        Answer result = new Answer();
        plugin.onMethodCall(new MethodCall(method,args), result);
        return result;
    }
    static void start() throws Exception {
        registry = new Registry();
        binding = new FlutterPluginBinding(registry);
        plugin = new RhwpRasterPlugin();
        plugin.onAttachedToEngine(binding);
        java.lang.reflect.Field available = RhwpRasterPlugin.class.getDeclaredField("nativeAvailable");
        available.setAccessible(true);
        available.setBoolean(plugin,true);
        Answer result=call("create",Map.of("width",100,"height",100));
        check(result.count==1 && result.error==null,"create failed");
        check(((Number)((Map<?,?>)result.value).get("textureId")).longValue()==0,"texture zero rejected");
    }
    static Map<String,Object> scene(long frame,long generation,int width,int height) {
        Map<String,Object> args=new HashMap<>();
        args.put("textureId",0L);args.put("generation",generation);args.put("frameId",frame);
        args.put("width",width);args.put("height",height);args.put("background",0xffdddddd);
        args.put("pages",List.of(Map.of("left",0,"top",0,"right",width,"bottom",height)));
        args.put("tiles",List.of());return args;
    }
    static void finish() { Looper.drainBackground();Looper.drainMain(); }
    static void stop() { plugin.onDetachedFromEngine(binding);finish(); }
    public static void main(String[] args) throws Exception {
        start();
        Answer first=call("present",scene(1,1,100,100));
        Answer latest=call("present",scene(2,1,100,100));
        check(first.count==1 && !first.posted(),"superseded frame acknowledged incorrectly");
        check(latest.count==0,"frame acknowledged before post");
        finish();
        check(latest.count==1 && latest.posted(),"latest frame was not posted exactly once");
        check(registry.producer.surface.posts==1,"coalescing drew an old frame");
        Answer stale=call("present",scene(1,1,100,100));
        check(stale.count==1 && !stale.posted(),"old frame replayed");
        Answer resized=call("present",scene(3,1,200,100));
        check(resized.count==1 && !resized.posted(),"resize used old generation");
        check(((Number)((Map<?,?>)resized.value).get("generation")).longValue()==2,"resize generation missing");
        Answer redrawn=call("present",scene(4,2,200,100));finish();
        check(redrawn.posted(),"resize failed to redraw");
        registry.producer.callback.onSurfaceCleanup();
        Answer hidden=call("present",scene(5,2,200,100));
        check(!hidden.posted(),"unavailable surface drew");
        registry.producer.callback.onSurfaceAvailable();
        Answer resumed=call("present",scene(6,4,200,100));finish();
        check(resumed.posted(),"resumed surface failed");
        Answer queued=call("present",scene(7,4,200,100));
        Answer disposed=call("destroy",Map.of("textureId",0L));
        check(queued.count==1 && !queued.posted(),"destroy did not cancel queued frame");
        check(!registry.producer.released && disposed.count==0,"producer released before renderer barrier");
        finish();check(disposed.count==1 && registry.producer.released,"destroy did not finish");stop();

        start();
        final Answer[] superseding = new Answer[1];
        registry.producer.surface.beforePost = () -> superseding[0] = call("present",scene(2,1,100,100));
        Answer inflight = call("present",scene(1,1,100,100));finish();
        check(inflight.count==1 && !inflight.posted(),"superseded in-flight scene was acknowledged");
        check(superseding[0].count==1 && superseding[0].posted(),"newest in-flight scene failed");
        check(registry.producer.surface.posts==2,"in-flight scene queue was not bounded");stop();

        start();registry.producer.surface.failHardware=true;
        check(!call("present",scene(1,1,100,100)).posted(),"premature canvas ack");finish();
        Answer second=call("present",scene(2,1,100,100));finish();
        check(second.posted() && registry.producer.surface.hardware==1 && registry.producer.surface.software==2,
            "software fallback retried hardware on CPU-owned Surface");
        Answer fallbackResize=call("present",scene(3,1,200,100));
        check(!fallbackResize.posted(),"resize accepted the old generation");
        Answer fallbackNew=call("present",scene(4,2,200,100));finish();
        check(fallbackNew.posted() && registry.producer.surface.hardware==1,
            "resize switched a CPU-owned Surface back to hardware");stop();

        start();registry.producer.surface.failAll=true;
        Answer failed=call("present",scene(1,1,100,100));finish();
        check(failed.count==1 && !failed.posted(),"failure was acknowledged as pixels");
        Map<?,?> event=MethodChannel.EVENTS.get(MethodChannel.EVENTS.size()-1);
        check("presentationFailed".equals(event.get("error")) && Boolean.FALSE.equals(event.get("available")),
            "fatal failure was not reported");stop();

        start();
        Answer tooLarge=call("present",scene(1,1,8192,8192));
        check("invalidArgument".equals(tooLarge.error),"viewport budget was not enforced");
        Answer invalid=call("present",scene(2,1,100,100));finish();
        check(invalid.posted(),"invalid arguments poisoned next frame");stop();
        System.out.println("Surface lifecycle/coalescing/fallback contracts passed");
    }
}
"""


class SurfaceLifecycleTest(unittest.TestCase):
    def test_production_plugin_queue_and_lifecycle(self):
        plugin = pathlib.Path(__file__).resolve().parents[1] / "src/main/java/kr/rhwp/raster/RhwpRasterPlugin.java"
        with tempfile.TemporaryDirectory(prefix="rhwp-surface-java-") as temporary:
            root = pathlib.Path(temporary)
            for path, source in {**ANDROID, **FLUTTER, **JSON}.items():
                target = root / path
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(textwrap.dedent(source))
            target = root / "kr/rhwp/raster/SurfaceLifecycleHarness.java"
            target.parent.mkdir(parents=True)
            target.write_text(textwrap.dedent(HARNESS))
            subprocess.run(["javac", "-J-XX:-UsePerfData", "-Xlint:all", "-Werror", "-d", str(root), str(plugin), str(plugin.with_name("RhwpGpuPlugin.java")),
                            *map(str, root.rglob("*.java"))], check=True)
            subprocess.run(["java", "-XX:-UsePerfData", "-cp", str(root), "kr.rhwp.raster.SurfaceLifecycleHarness"], check=True)


if __name__ == "__main__":
    unittest.main()
