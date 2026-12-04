#!/usr/bin/env python3
"""Production GPU queue/ownership contracts using deterministic platform fakes.

These run the actual Java plugin with a fake Native API, not an Android driver.
The separate JNI test exercises the production C boundary and EGL lifecycle.
"""
import importlib.util
import pathlib
import subprocess
import tempfile
import textwrap
import unittest

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("surface_fixtures", HERE / "test_surface_lifecycle.py")
fixtures = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fixtures)

HARNESS = r"""
package kr.rhwp.raster;
import android.os.Looper;
import android.view.Surface;
import io.flutter.embedding.engine.plugins.FlutterPlugin.FlutterPluginBinding;
import io.flutter.plugin.common.*;
import io.flutter.view.TextureRegistry;
import java.util.*;

public final class GpuLifecycleHarness {
    static void check(boolean value, String message) { if (!value) throw new AssertionError(message); }
    static Map<?, ?> map(Object value) { return (Map<?, ?>)value; }
    static final class Answer implements MethodChannel.Result {
        Object value; String error; int count;
        public void success(Object value) { this.value=value; count++; }
        public void error(String code,String message,Object details) { error=code; count++; }
        public void notImplemented() { error="notImplemented"; count++; }
        boolean accepted() { return value instanceof Map && Boolean.TRUE.equals(map(value).get("accepted")); }
    }
    static class Producer implements TextureRegistry.SurfaceProducer {
        final long id;
        Surface surface=new Surface(); Callback callback;
        boolean released; int width,height;
        Producer(long id) { this.id=id; }
        public long id() { return id; }
        public void setSize(int width,int height) { this.width=width;this.height=height; }
        public void setCallback(Callback value) { callback=value; }
        public Surface getSurface() { return surface; }
        public void release() { check(!released,"producer released twice");released=true; }
    }
    static final class ImageProducer extends Producer implements TextureRegistry.ImageConsumer {
        ImageProducer(long id) { super(id); }
    }
    static final class Registry implements TextureRegistry {
        final List<Producer> producers=new ArrayList<>();
        public SurfaceProducer createSurfaceProducer(SurfaceLifecycle mode) {
            long id = producers.size();
            Producer p = id == 0 ? new ImageProducer(id) : new Producer(id);
            producers.add(p); return p;
        }
    }
    static final class Api implements RhwpGpuPlugin.NativeApi {
        final Set<Long> released=new HashSet<>();
        int renders, swaps, attaches, closes, releases, unavailableAttaches;
        long stale=-1, failRelease=-1;
        String renderError="";
        boolean corruptStamp;
        Double returnedScale;
        Runnable duringRender;
        public Map<String,Object> info() {
            return Map.of("device",Map.of("vendor","fixture","renderer","fake","version","ES3",
                    "softwareRenderer",true,"hardwareAccelerationVerified",false));
        }
        public void attach(Surface surface,int width,int height) {
            attaches++;
            if (surface!=null && unavailableAttaches>0) {
                unavailableAttaches--;
                throw new RhwpGpuPlugin.Failure("notReady","resized window has its old buffer size");
            }
        }
        public Map<String,Object> metadata(Map<String,Object> args) {
            // P89 metadata remains usable after EGL owner shutdown.
            String op=(String)args.get("op");long id=((Number)args.get("snapshot")).longValue();
            if(op.equals("snapshotRelease")) {
                if(failRelease==id)throw new RhwpGpuPlugin.Failure("backendUnavailable","fixture release failure");
                check(released.add(id),"snapshot released twice: "+id);releases++;
                return Map.of("ok",true);
            }
            if(op.equals("snapshotInfo"))return Map.of("ok",true,"info",Map.of("profile","screen","current",stale!=id&&!released.contains(id)));
            check(op.equals("snapshotCheck"),"unexpected metadata operation");
            return Map.of("ok",true,"current",stale!=id&&!released.contains(id));
        }
        public Map<String,Object> render(RhwpGpuPlugin.Frame frame) {
            check(closes==0,"render after native owner close");renders++;
            for(long id:frame.ids)check(!released.contains(id),"released snapshot used by GPU");
            if(duringRender!=null) { Runnable f=duringRender;duringRender=null;f.run(); }
            if(!renderError.isEmpty())throw new RhwpGpuPlugin.Failure(renderError,"fixture render failure");
            Map<String,Object> nativeStamp=new HashMap<>(frame.stamp);
            if(corruptStamp)nativeStamp.put("revision",999L);
            if(returnedScale!=null)nativeStamp.put("deviceScale",returnedScale);
            return Map.of("ok",true,"frame",Map.of("backend","openGlGanesh","wholeFrameReadbacks",0L,"wholeFrameCpuUploads",0L,"stamp",nativeStamp,"replayMicros",132L,"flushSubmitMicros",47),"info",info());
        }
        public void swap() { check(closes==0,"swap after close");swaps++; }
        public Map<String,Object> trim(Map<String,Object> args) { return Map.of("ok",true,"before",64L,"after",0L,"trimmed",64L,"busy",false); }
        public void close() { closes++;check(closes==1,"native owner closed twice"); }
    }
    static final class Sink implements EventChannel.EventSink {
        final List<Map<?,?>> values=new ArrayList<>();
        boolean ended;
        public void success(Object value) { check(!ended,"event after stream ended");values.add(map(value)); }
        public void error(String code,String message,Object details) { throw new AssertionError(code); }
        public void endOfStream() { ended=true; }
    }
    static Sink sink;
    static RhwpGpuPlugin plugin;
    static Registry registry;
    static FlutterPluginBinding binding;
    static final List<Api> apis=new ArrayList<>();
    static void start() {
        registry=new Registry();binding=new FlutterPluginBinding(registry);apis.clear();
        plugin=new RhwpGpuPlugin((path,generation)->{Api api=new Api();apis.add(api);return api;});
        plugin.onAttachedToEngine(binding);sink=new Sink();plugin.onListen(null,sink);
    }
    static void finish() { Looper.drainBackground();Looper.drainMain(); }
    static Answer call(String method,Map<String,Object> args) {
        Answer answer=new Answer();plugin.onMethodCall(new MethodCall(method,args),answer);return answer;
    }
    static long create() {
        Answer answer=call("create",Map.of("libraryPath","librhwp_native_ffi.so"));
        check(answer.count==1&&answer.error==null,"create rejected");
        check(Boolean.FALSE.equals(map(answer.value).get("ready")),"ready before EGL initialization");
        long id=((Number)map(answer.value).get("textureId")).longValue();finish();
        check(Boolean.TRUE.equals(status(id).get("ready")),"context failed to initialize");
        check(Boolean.valueOf(id == 0).equals(status(id).get("frameFreezeSupported")),
                "frame freeze must match the image-consuming SurfaceProducer");
        return id;
    }
    static Map<?,?> status(long id) { return map(call("status",Map.of("textureId",id)).value); }
    static Map<String,Object> frame(long id,long view,long... snapshots) {
        long device=((Number)status(id).get("deviceGeneration")).longValue();
        List<Map<String,Object>> pages=new ArrayList<>();
        for(long snapshot:snapshots)pages.add(Map.of("snapshot",snapshot,"scale",1.0,"originX",0.0,"originY",0.0,"backgroundColor",0xffffffffL));
        return new HashMap<>(Map.of("textureId",id,"width",200,"height",120,"clearColor",0xffddddddL,
                "stamp",Map.of("documentId",5L,"revision",1L,"fontGeneration",0L,"viewGeneration",view,"deviceGeneration",device,"deviceScale",1.0),"placements",pages));
    }
    static void stop() { plugin.onDetachedFromEngine(binding);finish(); }
    public static void main(String[] args) {
        start();long id=create();check(id==0,"first texture zero changed");Api api=apis.get(0);
        Answer first=call("submit",frame(id,1,1,2));
        Answer excessive=call("submit",frame(id,2,3));
        check(first.count==0&&"backpressure".equals(excessive.error),"unbounded pending submits");
        finish();check(first.count==1&&first.accepted(),"submission missing ownership receipt");
        check(api.renders==1&&api.swaps==1&&api.releases==0,"latest snapshots not retained after draw");
        check(sink.values.size()==1&&((Number)sink.values.get(0).get("textureId")).longValue()==0,
                "producer-ready did not deliver texture zero");
        check(sink.values.get(0).get("stamp").equals(status(id).get("renderedStamp"))&&
                ((Number)sink.values.get(0).get("serial")).longValue()==1,"ready event lacked posted stamp/serial");
        check(Boolean.TRUE.equals(status(id).get("hasFrame")),"posted frame missing");
        check(Long.valueOf(132).equals(status(id).get("replayMicros")) && Long.valueOf(47).equals(status(id).get("flushSubmitMicros")) && ((Long)status(id).get("eglSwapMicros"))>=0,"posted frame lost its host timings");
        check(((List<?>)map(first.value).get("acceptedSnapshots")).size()==2,"batch receipt incomplete");
        Answer second=call("submit",frame(id,2,3));
        check(sink.values.size()==1,"producer-ready sent before GPU swap");
        check(Boolean.TRUE.equals(status(id).get("hasFrame")),"new pending revision hid previous frame");
        finish();check(second.accepted()&&api.released.equals(Set.of(1L,2L)),"old batch not released exactly once");
        Producer producer=registry.producers.get(0);
        producer.callback.onSurfaceCleanup();
        check(Boolean.FALSE.equals(status(id).get("hasFrame"))&&Boolean.FALSE.equals(status(id).get("ready")),"cleanup kept old Surface pixels visible");
        producer.surface=new Surface();producer.callback.onSurfaceAvailable();finish();
        check(api.renders==3&&api.swaps==3&&api.releases==2,"resume did not replay owned batch");
        check(((Number)sink.values.get(sink.values.size()-1).get("serial")).longValue()==3,
                "Surface replay did not advance producer notice");
        check(Boolean.TRUE.equals(status(id).get("hasFrame")),"resumed Surface not ready");
        Map<String,Object> resized=frame(id,3,4);resized.put("width",400);resized.put("height",200);
        Answer resize=call("submit",resized);check(Boolean.FALSE.equals(status(id).get("hasFrame")),"resize kept old pixel extent");
        int notices=sink.values.size();plugin.onCancel(null);finish();
        check(sink.values.size()==notices,"canceled event sink received late frame");
        Sink previousSink=sink;sink=new Sink();plugin.onListen(null,sink);finish();
        check(sink.values.size()==1&&previousSink.values.size()==notices,"new listener missed current publication or revived old listener");
        check(resize.accepted()&&api.released.contains(3L),"resize ownership failed");
        api.stale=99;
        Answer stale=call("submit",frame(id,4,99));finish();
        check(stale.count==1&&!stale.accepted()&&Boolean.FALSE.equals(map(stale.value).get("accepted")),"preaccept failure left ownership ambiguous");
        check(!api.released.contains(99L),"plugin released an unaccepted handle");
        Answer trim=call("trimCache",Map.of("textureId",id,"deviceGeneration",status(id).get("deviceGeneration"),"requestId",1L,"targetBytes",0L));
        finish();check(trim.error==null&&((Number)map(trim.value).get("trimmed")).longValue()==64,"trim receipt failed");
        Answer close=call("close",Map.of("textureId",id));
        check(close.count==0&&!producer.released,"close skipped render barrier");finish();
        check(close.count==1&&producer.released&&api.closes==1&&api.released.contains(4L),"close did not release batch and context");
        check(Boolean.TRUE.equals(map(close.value).get("cleanupComplete"))&&Boolean.FALSE.equals(map(close.value).get("registered")),"retirement unconfirmed");
        check(((List<?>)map(close.value).get("acceptedSnapshots")).equals(List.of(4L)),"late ownership receipt lost at close");
        call("close",Map.of("textureId",id));finish();check(api.closes==1,"close not idempotent");stop();
        check(sink.ended,"engine detach did not end ready stream");

        start();id=create();api=apis.get(0);final long current=id;
        final Answer[] closing={null};api.duringRender=()->closing[0]=call("close",Map.of("textureId",current));
        Answer late=call("submit",frame(id,1,11));finish();
        check(late.accepted()&&late.count==1,"late acceptance lost after close");
        check(api.swaps==0&&api.released.equals(Set.of(11L))&&closing[0].count==1,"in-flight close published or leaked");stop();

        start();id=create();api=apis.get(0);Producer p=registry.producers.get(0);
        api.duringRender=()->{p.callback.onSurfaceCleanup();p.surface=new Surface();p.callback.onSurfaceAvailable();};
        Answer recreated=call("submit",frame(id,1,21));finish();
        check(recreated.accepted()&&api.renders==2&&api.swaps==1,"Surface replacement published stale work or failed replay");
        check(api.releases==0&&Boolean.TRUE.equals(status(id).get("hasFrame")),"recreation released current snapshot");stop();

        start();id=create();api=apis.get(0);api.renderError="deviceLost";
        Answer lost=call("submit",frame(id,1,31));finish();
        check(lost.accepted()&&"deviceLost".equals(status(id).get("errorCode")),"device loss changed accepted ownership");
        check(!api.released.contains(31L)&&Boolean.FALSE.equals(status(id).get("nativeGpuActive")),"lost context misreported or released owned handle early");
        stop();check(api.released.contains(31L)&&api.closes==1,"lost context did not retire");

        start();id=create();api=apis.get(0);call("submit",frame(id,1,41));finish();api.failRelease=41;
        Answer pending=call("close",Map.of("textureId",id));finish();
        check(Boolean.FALSE.equals(map(pending.value).get("cleanupComplete"))&&registry.producers.get(0).released&&api.closes==1,"failed snapshot release blocked EGL teardown or claimed cleanup");
        api.failRelease=-1;Answer retried=call("close",Map.of("textureId",id));finish();
        check(Boolean.TRUE.equals(map(retried.value).get("cleanupComplete"))&&api.releases==1,"bounded explicit cleanup retry failed");stop();

        start();id=create();api=apis.get(0);call("submit",frame(id,1,45));finish();api.failRelease=45;
        Api detached=api;stop();
        check(detached.closes==1&&registry.producers.get(0).released&&!detached.released.contains(45L),"detach stranded EGL or lost failed metadata ownership");
        start();long retained=create();
        check("backpressure".equals(call("create",Map.of("libraryPath","librhwp_native_ffi.so")).error),"failed detached batch refunded its global credit");
        detached.failRelease=-1;
        check(create()==1&&detached.released.equals(Set.of(45L)),"detached metadata retry did not finish exactly once");
        check(Boolean.TRUE.equals(status(retained).get("ready")),"metadata retirement touched another live GPU owner");stop();

        start();long a=create(),b=create();
        Answer limit=call("create",Map.of("libraryPath","librhwp_native_ffi.so"));check("backpressure".equals(limit.error),"live context quota missing");
        call("close",Map.of("textureId",a));
        check("backpressure".equals(call("create",Map.of("libraryPath","librhwp_native_ffi.so")).error),"retiring context credit refunded before barrier");
        finish();check(create()==2,"retired context slot not recovered");
        Map<String,Object> large=frame(b,1,51);large.put("width",8192);large.put("height",8192);
        check("targetTooLarge".equals(call("submit",large).error),"viewport budget not enforced");
        Map<String,Object> wide=frame(b,1,52);wide.put("width",4097);wide.put("height",100);
        check("targetTooLarge".equals(call("submit",wide).error),"single-target Native dimension limit diverged");stop();

        start();id=create();api=apis.get(0);api.unavailableAttaches=1;
        Map<String,Object> tablet=frame(id,1,53);tablet.put("width",2560);tablet.put("height",1600);
        Answer delayed=call("submit",tablet);finish();
        check(delayed.accepted() && api.swaps==0,"transient window failure lost the ownership receipt");
        finish();
        check(api.attaches==2 && api.renders==1 && api.swaps==1 && Boolean.TRUE.equals(status(id).get("hasFrame")),
                "accepted tablet surface was never retried");
        check(delayed.count==1 && api.releases==0 && Long.valueOf(1).equals(status(id).get("acceptedSerial")),
                "window retry repeated acceptance or released snapshot");stop();

        start();id=create();api=apis.get(0);api.unavailableAttaches=20;
        call("submit",frame(id,1,54));
        for(int i=0;i<10;i++)finish();
        check(api.attaches==5 && api.swaps==0 && "targetUnavailable".equals(status(id).get("errorCode")),
                "unusable Surface failed to report the bounded recovery outcome");stop();

        // Android reports this 292-dpi tablet density as a promoted float.
        // Older Native JSON readers return its immediate double neighbor.
        double tabletScale = (double)(292f / 160f);
        for (int steps : new int[]{0, 1, 2}) {
            start(); id=create(); api=apis.get(0);
            Map<String,Object> fractionalFrame=frame(id,1,71);
            fractionalFrame.put("width",2800); fractionalFrame.put("height",1481);
            Map<?,?> submitted=map(fractionalFrame.get("stamp"));
            fractionalFrame.put("stamp",Map.of("documentId",5L,"revision",1L,"fontGeneration",0L,
                    "viewGeneration",1L,"deviceGeneration",submitted.get("deviceGeneration"),"deviceScale",tabletScale));
            api.returnedScale = steps<=1 ? Math.nextUp(tabletScale) : Math.nextUp(Math.nextUp(tabletScale));
            if (steps==0) { final Api active=api; active.duringRender=()->active.stale=71; }
            Answer fractional=call("submit",fractionalFrame);finish();
            check(fractional.accepted(),"tablet geometry was rejected at admission");
            if (steps==1) {
                check(api.swaps==1 && Boolean.TRUE.equals(status(id).get("hasFrame")),"fractional-DPR frame was discarded");
                check(map(status(id).get("renderedStamp")).get("deviceScale").equals(tabletScale),"Flutter cannot match its posted frame");
            } else if (steps==0) {
                check(api.swaps==0 && !Boolean.TRUE.equals(status(id).get("hasFrame")),"stale snapshot was published");
            } else {
                check(api.swaps==0 && Boolean.FALSE.equals(status(id).get("nativeGpuActive")),"different scale was published");
            }
            stop();
        }
        start();id=create();api=apis.get(0);api.corruptStamp=true;
        Answer mismatch=call("submit",frame(id,1,55));finish();
        check(mismatch.accepted()&&api.swaps==0&&"backendUnavailable".equals(status(id).get("errorCode")),"Native frame stamp was not verified before swap");
        check(!status(id).containsKey("wholeFrameReadbacks")&&!status(id).containsKey("eglSwapMicros")&&Boolean.FALSE.equals(status(id).get("nativeGpuActive")),"failed replay advertised invented GPU metrics");stop();
        start();id=create();call("submit",frame(id,1,59));finish();
        Producer hidden=registry.producers.get(0);hidden.callback.onSurfaceCleanup();Looper.drainMain();
        Map<?,?> unavailable=sink.values.get(sink.values.size()-1);
        check("producerUnavailable".equals(unavailable.get("event"))&&
                ((Number)unavailable.get("serial")).longValue()==1&&unavailable.get("stamp").equals(status(id).get("renderedStamp")),
                "foreground Surface loss lacked a full-stamp status hint");
        hidden.surface=new Surface();hidden.callback.onSurfaceAvailable();finish();
        check("producerReady".equals(sink.values.get(sink.values.size()-1).get("event")),"resumed publication lacked ready event");stop();

        start();id=create();
        call("submit",frame(id,1,61));Looper.drainBackground();
        plugin.onDetachedFromEngine(binding);finish();
        check(sink.ended&&sink.values.isEmpty(),"queued producer event escaped after detach");
        System.out.println("GPU snapshot ownership, queue, lifecycle, device loss, retirement and ready-event contracts passed");
    }
}
"""

class GpuLifecycleTest(unittest.TestCase):
    def test_production_gpu_actor(self):
        plugin = HERE.parent / "src/main/java/kr/rhwp/raster/RhwpGpuPlugin.java"
        with tempfile.TemporaryDirectory(prefix="rhwp-gpu-java-") as temporary:
            root = pathlib.Path(temporary)
            for path, source in {**fixtures.ANDROID, **fixtures.FLUTTER, **fixtures.JSON}.items():
                p = root / path
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text(textwrap.dedent(source))
            p = root / "kr/rhwp/raster/GpuLifecycleHarness.java"
            p.parent.mkdir(parents=True)
            p.write_text(textwrap.dedent(HARNESS))
            subprocess.run(["javac", "-J-XX:-UsePerfData", "-Xlint:all", "-Werror", "-d", str(root), str(plugin),
                            *map(str, root.rglob("*.java"))], check=True)
            subprocess.run(["java", "-XX:-UsePerfData", "-cp", str(root), "kr.rhwp.raster.GpuLifecycleHarness"], check=True)

if __name__ == "__main__":
    unittest.main()
