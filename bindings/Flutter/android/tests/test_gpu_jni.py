#!/usr/bin/env python3
"""Run the production C/JNI bridge with a host JVM and fake EGL/Native ABI.

This checks thread ownership, bounds, loader, Surface references, make-current,
cleanup ordering and context loss. It does not claim GPU pixel correctness.
"""
import os
import pathlib
import shutil
import subprocess
import tempfile
import textwrap
import unittest

EGL = r"""
#ifndef FIXTURE_EGL_H
#define FIXTURE_EGL_H
#include <stdint.h>
typedef void *EGLDisplay, *EGLContext, *EGLSurface, *EGLConfig, *EGLNativeDisplayType, *EGLNativeWindowType;
typedef int32_t EGLint;
typedef unsigned int EGLBoolean;
typedef void (*__eglMustCastToProperFunctionPointerType)(void);
#define EGL_NO_CONTEXT ((void*)0)
#define EGL_NO_SURFACE ((void*)0)
#define EGL_NO_DISPLAY ((void*)0)
#define EGL_DEFAULT_DISPLAY ((void*)0)
#define EGL_SUCCESS 0x3000
#define EGL_CONTEXT_LOST 0x300E
#define EGL_BAD_SURFACE 0x300D
#define EGL_SURFACE_TYPE 0x3033
#define EGL_RENDERABLE_TYPE 0x3040
#define EGL_WINDOW_BIT 4
#define EGL_PBUFFER_BIT 1
#define EGL_RED_SIZE 0x3024
#define EGL_GREEN_SIZE 0x3023
#define EGL_BLUE_SIZE 0x3022
#define EGL_ALPHA_SIZE 0x3021
#define EGL_DEPTH_SIZE 0x3025
#define EGL_STENCIL_SIZE 0x3026
#define EGL_NONE 0x3038
#define EGL_SAMPLE_BUFFERS 0x3032
#define EGL_SAMPLES 0x3031
#define EGL_NATIVE_VISUAL_ID 0x302E
#define EGL_CONTEXT_CLIENT_VERSION 0x3098
#define EGL_OPENGL_ES_API 0x30A0
#define EGL_WIDTH 0x3057
#define EGL_HEIGHT 0x3056
EGLDisplay eglGetDisplay(EGLNativeDisplayType);
EGLBoolean eglInitialize(EGLDisplay,EGLint*,EGLint*);
EGLBoolean eglBindAPI(unsigned int);
EGLBoolean eglChooseConfig(EGLDisplay,const EGLint*,EGLConfig*,EGLint,EGLint*);
EGLBoolean eglGetConfigAttrib(EGLDisplay,EGLConfig,EGLint,EGLint*);
EGLContext eglCreateContext(EGLDisplay,EGLConfig,EGLContext,const EGLint*);
EGLSurface eglCreatePbufferSurface(EGLDisplay,EGLConfig,const EGLint*);
EGLSurface eglCreateWindowSurface(EGLDisplay,EGLConfig,EGLNativeWindowType,const EGLint*);
EGLBoolean eglQuerySurface(EGLDisplay,EGLSurface,EGLint,EGLint*);
EGLBoolean eglMakeCurrent(EGLDisplay,EGLSurface,EGLSurface,EGLContext);
EGLContext eglGetCurrentContext(void);
EGLDisplay eglGetCurrentDisplay(void);
EGLint eglGetError(void);
__eglMustCastToProperFunctionPointerType eglGetProcAddress(const char*);
EGLBoolean eglDestroySurface(EGLDisplay,EGLSurface);
EGLBoolean eglDestroyContext(EGLDisplay,EGLContext);
EGLBoolean eglSwapBuffers(EGLDisplay,EGLSurface);
EGLBoolean eglTerminate(EGLDisplay);
#endif
"""
WINDOW = r"""
#ifndef FIXTURE_WINDOW_H
#define FIXTURE_WINDOW_H
#include <stdint.h>
typedef struct ANativeWindow { int width,height; } ANativeWindow;
void ANativeWindow_release(ANativeWindow*);
int32_t ANativeWindow_setBuffersGeometry(ANativeWindow*,int32_t,int32_t,int32_t);
#endif
"""
WINDOW_JNI = '#include <jni.h>\n#include "native_window.h"\nANativeWindow* ANativeWindow_fromSurface(JNIEnv*,jobject);\n'
PLATFORM = r"""
#define _GNU_SOURCE
#define _POSIX_C_SOURCE 200809L
#include <EGL/egl.h>
#include <android/native_window_jni.h>
#include <assert.h>
#include <dlfcn.h>
#include <jni.h>
#include <stdlib.h>
#include <string.h>
typedef struct Size {int width,height;} Size;
static int live_contexts, live_surfaces, live_windows, swaps, terminates, failure;
static _Thread_local EGLContext current_context;
static _Thread_local EGLDisplay current_display;
static _Thread_local EGLSurface current_surface;
static _Thread_local EGLint last_error;
static char* module_path;
EGLDisplay eglGetDisplay(EGLNativeDisplayType display) {(void)display;return (void*)0x10;}
EGLBoolean eglInitialize(EGLDisplay display,EGLint* major,EGLint* minor) {(void)major;(void)minor;return display==(void*)0x10;}
EGLBoolean eglBindAPI(unsigned int api) {return api==EGL_OPENGL_ES_API;}
EGLBoolean eglChooseConfig(EGLDisplay display,const EGLint* attrs,EGLConfig* config,EGLint size,EGLint* count) {
 (void)display;(void)size;assert(attrs[0]==EGL_SURFACE_TYPE && attrs[1]==(EGL_WINDOW_BIT|EGL_PBUFFER_BIT));
 *config=(void*)0x20;*count=1;return 1;
}
EGLBoolean eglGetConfigAttrib(EGLDisplay display,EGLConfig config,EGLint attr,EGLint* out) {
 (void)display;(void)config;*out=attr==EGL_STENCIL_SIZE||attr==EGL_RED_SIZE||attr==EGL_GREEN_SIZE||attr==EGL_BLUE_SIZE||attr==EGL_ALPHA_SIZE?8:attr==EGL_NATIVE_VISUAL_ID?1:0;return 1;
}
EGLContext eglCreateContext(EGLDisplay display,EGLConfig config,EGLContext shared,const EGLint* attrs) {
 (void)display;(void)config;assert(shared==EGL_NO_CONTEXT && attrs[0]==EGL_CONTEXT_CLIENT_VERSION && attrs[1]==3);
 live_contexts++;return malloc(1);
}
EGLSurface eglCreatePbufferSurface(EGLDisplay display,EGLConfig config,const EGLint* attrs) {
 (void)display;(void)config;Size* p=malloc(sizeof(*p));p->width=attrs[1];p->height=attrs[3];live_surfaces++;return p;
}
EGLSurface eglCreateWindowSurface(EGLDisplay display,EGLConfig config,EGLNativeWindowType window,const EGLint* attrs) {
 (void)display;(void)config;(void)attrs;ANativeWindow* w=window;Size* p=malloc(sizeof(*p));p->width=w->width;p->height=w->height;live_surfaces++;return p;
}
EGLBoolean eglQuerySurface(EGLDisplay display,EGLSurface surface,EGLint attr,EGLint* out) {
 (void)display;Size* p=surface;*out=attr==EGL_WIDTH?p->width:p->height;return 1;
}
EGLBoolean eglMakeCurrent(EGLDisplay display,EGLSurface draw,EGLSurface read,EGLContext context) {
 assert(draw==read);current_context=context;current_display=context?display:EGL_NO_DISPLAY;current_surface=draw;return 1;
}
EGLContext eglGetCurrentContext(void) {return current_context;}
EGLDisplay eglGetCurrentDisplay(void) {return current_display;}
EGLint eglGetError(void) {EGLint result=last_error;last_error=EGL_SUCCESS;return result;}
static const unsigned char* get_string(unsigned int key) {(void)key;return (const unsigned char*)"fixture";}
__eglMustCastToProperFunctionPointerType eglGetProcAddress(const char* name) {
 return strcmp(name,"glGetString")==0?(__eglMustCastToProperFunctionPointerType)get_string:NULL;
}
EGLBoolean eglDestroySurface(EGLDisplay display,EGLSurface surface) {(void)display;free(surface);live_surfaces--;return 1;}
EGLBoolean eglDestroyContext(EGLDisplay display,EGLContext context) {(void)display;free(context);live_contexts--;return 1;}
EGLBoolean eglSwapBuffers(EGLDisplay display,EGLSurface surface) {
 assert(display==current_display && surface==current_surface && current_context);
 if(failure) {last_error=failure==2?EGL_CONTEXT_LOST:EGL_BAD_SURFACE;failure=0;return 0;}
 swaps++;return 1;
}
EGLBoolean eglTerminate(EGLDisplay display) {(void)display;terminates++;return 1;}
ANativeWindow* ANativeWindow_fromSurface(JNIEnv* env,jobject surface) {
 (void)env;if(!surface)return NULL;ANativeWindow* window=calloc(1,sizeof(*window));live_windows++;return window;
}
void ANativeWindow_release(ANativeWindow* window) {free(window);live_windows--;}
int32_t ANativeWindow_setBuffersGeometry(ANativeWindow* window,int32_t width,int32_t height,int32_t format) {
 assert(format==1);window->width=width;window->height=height;return 0;
}
JNIEXPORT void JNICALL Java_kr_rhwp_raster_RhwpGpuPlugin_fixtureFailure(JNIEnv* env,jclass type,jint value) {
 (void)env;(void)type;failure=value;
}
JNIEXPORT void JNICALL Java_kr_rhwp_raster_RhwpGpuPlugin_fixturePin(JNIEnv* env,jclass type,jstring path) {
 (void)type;const char* p=(*env)->GetStringUTFChars(env,path,NULL);module_path=strdup(p);assert(module_path);(*env)->ReleaseStringUTFChars(env,path,p);
}
JNIEXPORT jlongArray JNICALL Java_kr_rhwp_raster_RhwpGpuPlugin_fixtureStats(JNIEnv* env,jclass type) {
 (void)type;void* pinned=dlopen(module_path,RTLD_NOW|RTLD_NOLOAD);assert(pinned);
 typedef int(*Counter)(int);Counter counter=NULL;void* symbol=dlsym(pinned,"fixture_counter");memcpy(&counter,&symbol,sizeof(counter));assert(counter);
 jlong values[]={live_contexts,live_surfaces,live_windows,swaps,terminates,counter(0),counter(1),counter(2)};
 dlclose(pinned);
 jlongArray result=(*env)->NewLongArray(env,8);(*env)->SetLongArrayRegion(env,result,0,8,values);return result;
}
"""
NATIVE = r"""
#define _POSIX_C_SOURCE 200809L
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef const void*(*Loader)(void*,const char*);
typedef int32_t(*Current)(void*,uint64_t);
static uint64_t next=1;
static struct {uint64_t context;Current current;void* user;int active;} owners[32];
static int active,released,abandoned;
static char* json(const char* value) {return strdup(value);}
char* rhwp_session_capabilities(void) {return json("{\"gpuGl\":{\"hostFboRendering\":true},\"presentation\":{\"workerRenderSnapshots\":true,\"crossThreadHandles\":true,\"fullStampChecks\":true}}");}
void rhwp_string_free(char* value) {free(value);}
char* rhwp_gl_presenter_create(uint64_t context,uint64_t generation,Loader loader,Current current,void* user,const uint8_t* config,size_t length) {
 assert(generation>0 && length>0 && strstr((const char*)config,"\"maxPixels\":8388608") && strstr((const char*)config,"\"maxTargetBytes\":33554432"));
 assert(current(user,context)==1 && loader(user,"glGetString") && loader(user,"glUnprovided"));
 uint64_t id=next++;assert(id<32);owners[id].context=context;owners[id].current=current;owners[id].user=user;owners[id].active=1;active++;
 char result[512];snprintf(result,sizeof(result),"{\"ok\":true,\"presenter\":%llu,\"info\":{\"device\":{\"renderer\":\"fixture 🚀\"}}}",(unsigned long long)id);return json(result);
}
char* rhwp_gl_presenter_request(uint64_t id,const uint8_t* bytes,size_t length) {
 assert(id<32&&owners[id].active&&length>0);const char* request=(const char*)bytes;
 if(strstr(request,"\"abandon\"")) {owners[id].active=0;active--;abandoned++;return json("{\"ok\":true}");}
 assert(owners[id].current(owners[id].user,owners[id].context)==1);
 if(strstr(request,"\"release\"")) {owners[id].active=0;active--;released++;return json("{\"ok\":true}");}
 if(strstr(request,"\"render\"")) {
  assert(strstr(request,"\"fbo\":0")&&strstr(request,"\"origin\":\"bottomLeft\""));
  return json("{\"ok\":true,\"frame\":{\"backend\":\"openGlGanesh\",\"wholeFrameReadbacks\":0,\"wholeFrameCpuUploads\":0}}");
 }
 return json("{\"ok\":true}");
}
char* rhwp_presentation_request(const uint8_t* bytes,size_t length) {(void)bytes;assert(length>0);return json("{\"ok\":true,\"current\":true}");}
int fixture_counter(int field) {return field==0?active:field==1?released:abandoned;}
"""
JAVA = r"""
package kr.rhwp.raster;
import android.view.Surface;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.regex.*;
public final class RhwpGpuPlugin {
    private static native byte[] nativeCreate(String path,long generation);
    private static native byte[] nativeAttach(long handle,Surface surface,int width,int height);
    private static native byte[] nativeRequest(long handle,String json,boolean metadata);
    private static native byte[] nativeMetadata(String path,String json);
    private static native byte[] nativeSwap(long handle);
    private static native boolean nativeClose(long handle);
    private static native void fixtureFailure(int code);
    private static native long[] fixtureStats();
    private static native void fixturePin(String path);
    static void check(boolean ok,String message) {if(!ok)throw new AssertionError(message);}
    static String text(byte[] value) {return new String(value,StandardCharsets.UTF_8);}
    static long create(String path,long generation) {
        String value=text(nativeCreate(path,generation));
        check(value.contains("\"ok\":true")&&value.contains("🚀"),"JNI create/UTF8 failed: "+value);
        Matcher matcher=Pattern.compile("\"handle\":([0-9]+)").matcher(value);check(matcher.find(),"missing handle");return Long.parseLong(matcher.group(1));
    }
    static String render(long id,int w,int h) {
        return "{\"op\":\"render\",\"target\":{\"fbo\":0,\"width\":"+w+",\"height\":"+h+",\"origin\":\"bottomLeft\"}}";
    }
    static void ok(byte[] value) {String reply=text(value);check(reply.contains("\"ok\":true"),reply);}
    static void error(byte[] value,String code) {check(text(value).contains("\"code\":\""+code+"\""),"wrong JNI error: "+text(value));}
    public static void main(String[] args) throws Exception {
        System.load(args[0]);fixturePin(args[1]);
        long a=create(args[1],1),b=create(args[1],2);
        error(nativeCreate(args[1],3),"backpressure");
        error(nativeAttach(a,new Surface(),8192,8192),"targetTooLarge");
        error(nativeAttach(a,new Surface(),4097,100),"targetTooLarge");
        error(nativeRequest(a,render(a,100,60),false),"notReady");
        ok(nativeAttach(a,new Surface(),100,60));ok(nativeRequest(a,render(a,100,60),false));ok(nativeSwap(a));
        ok(nativeAttach(b,new Surface(),120,80));ok(nativeRequest(b,render(b,120,80),false));ok(nativeSwap(b));
        // A second owner changes the thread's current EGL context. Request must
        // restore its own current context before entering the Native GL ABI.
        ok(nativeRequest(a,render(a,100,60),false));ok(nativeSwap(a));
        error(nativeRequest(a,render(a,101,60),false),"notReady");
        Thread foreign=new Thread(()->{
            error(nativeRequest(a,"{\"op\":\"info\"}",false),"invalidHandle");
            check(!nativeClose(a),"foreign thread destroyed context");
        });foreign.start();foreign.join();
        error(nativeRequest(a," ".repeat(128*1024+1),true),"limitExceeded");
        ok(nativeAttach(a,null,1,1));error(nativeSwap(a),"notReady");
        ok(nativeAttach(a,new Surface(),200,140));ok(nativeRequest(a,render(a,200,140),false));
        fixtureFailure(1);error(nativeSwap(a),"notReady");
        ok(nativeAttach(a,new Surface(),200,140));ok(nativeRequest(a,render(a,200,140),false));ok(nativeSwap(a));
        check(nativeClose(a)&&!nativeClose(a),"close must reject stale native handle");
        error(nativeRequest(a,"{}",true),"invalidHandle");
        ok(nativeRequest(b,render(b,120,80),false));fixtureFailure(2);error(nativeSwap(b),"deviceLost");
        error(nativeRequest(b,render(b,120,80),false),"deviceLost");
        check(nativeClose(b),"lost context did not abandon/release");
        // Native metadata and its Rust TLS destructors outlive every EGL owner.
        ok(nativeMetadata(args[1],"{\"op\":\"stats\"}"));
        Thread metadataThread=new Thread(()->ok(nativeMetadata(args[1],"{\"op\":\"stats\"}")));
        metadataThread.start();metadataThread.join();
        long[] stats=fixtureStats();
        check(stats[0]==0&&stats[1]==0&&stats[2]==0&&stats[4]==0,"EGL/window leak or shared display terminated: "+Arrays.toString(stats));
        check(stats[5]==0&&stats[6]==1&&stats[7]==1,"Native presenter release/abandon ordering failed: "+Arrays.toString(stats));
        long c=create(args[1],3);check(c!=a&&c!=b&&nativeClose(c),"native handle reused or credit not reclaimed");
        System.out.println("Production JNI fake-EGL/Native dispatch, thread, resize, UTF8, loss and cleanup contracts passed");
    }
}
"""

class GpuJniTest(unittest.TestCase):
    def test_production_jni_egl_lifecycle(self):
        source = pathlib.Path(__file__).resolve().parents[2] / "src/android_gpu.c"
        javac = pathlib.Path(shutil.which("javac")).resolve()
        java_home = javac.parents[1]
        with tempfile.TemporaryDirectory(prefix="rhwp-gpu-jni-") as temporary:
            root = pathlib.Path(temporary)
            files = {"EGL/egl.h": EGL, "EGL/eglext.h": "", "android/native_window.h": WINDOW,
                     "android/native_window_jni.h": WINDOW_JNI, "platform.c": PLATFORM, "native.c": NATIVE,
                     "gles.c": "void glUnprovided(void) {}\n", "android/view/Surface.java": "package android.view; public final class Surface {}\n",
                     "kr/rhwp/raster/RhwpGpuPlugin.java": JAVA}
            for path, value in files.items():
                p = root / path
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text(textwrap.dedent(value))
            cc = [os.environ.get("CC", "cc"), "-std=c11", "-O2", "-fPIC", "-shared", "-Wall", "-Wextra", "-Werror"]
            subprocess.run([*cc, str(root / "native.c"), "-o", str(root / "native.so")], check=True)
            subprocess.run([*cc, str(root / "gles.c"), "-o", str(root / "libGLESv3.so")], check=True)
            subprocess.run([*cc, "-I" + str(root), "-I" + str(java_home / "include"), "-I" + str(java_home / "include/linux"),
                            str(source), str(root / "platform.c"), "-o", str(root / "bridge.so"), "-pthread", "-ldl"], check=True)
            subprocess.run([str(javac), "-J-XX:-UsePerfData", "-Xlint:all", "-Werror", "-d", str(root),
                            *map(str, root.rglob("*.java"))], check=True)
            env = dict(os.environ)
            env["LD_LIBRARY_PATH"] = str(root) + (":" + env["LD_LIBRARY_PATH"] if env.get("LD_LIBRARY_PATH") else "")
            subprocess.run(["java", "-XX:-UsePerfData", "-Xcheck:jni", "-cp", str(root), "kr.rhwp.raster.RhwpGpuPlugin",
                            str(root / "bridge.so"), str(root / "native.so")], env=env, check=True)

if __name__ == "__main__":
    unittest.main()
