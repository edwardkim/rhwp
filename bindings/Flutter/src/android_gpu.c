#define _XOPEN_SOURCE 700
#define _POSIX_C_SOURCE 200809L
#include "android_gpu.h"

#include <EGL/egl.h>
#include <EGL/eglext.h>
#include <android/native_window.h>
#include <android/native_window_jni.h>
#include <dlfcn.h>
#include <jni.h>
#include <limits.h>
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define MAX_CONTEXTS 2
#define MAX_JSON (128u * 1024u)
#ifndef EGL_OPENGL_ES3_BIT_KHR
#define EGL_OPENGL_ES3_BIT_KHR 0x0040
#endif

typedef const void* (*GetProc)(void*, const char*);
typedef int32_t (*IsCurrent)(void*, uint64_t);
typedef char* (*GlCreate)(uint64_t, uint64_t, GetProc, IsCurrent, void*, const uint8_t*, size_t);
typedef char* (*GlRequest)(uint64_t, const uint8_t*, size_t);
typedef char* (*Metadata)(const uint8_t*, size_t);
typedef char* (*Capabilities)(void);
typedef void (*FreeString)(char*);

typedef struct Context {
  uint64_t id, generation, presenter;
  pthread_t owner;
  void* library;
  void* gles;
  GlCreate create;
  GlRequest request;
  Metadata metadata;
  FreeString free_string;
  EGLDisplay display;
  EGLConfig config;
  EGLContext context;
  EGLSurface parking, surface;
  ANativeWindow* window;
  EGLint stencil;
  int width, height, lost;
} Context;

static pthread_mutex_t contexts_mutex = PTHREAD_MUTEX_INITIALIZER;
static Context* contexts[MAX_CONTEXTS];
static uint64_t next_context = 1;

/* Rust registers TLS destructors in the calling Java render thread even after
 * its last presenter closes. Keep every accepted image resident until process
 * exit. Four identities bound alternate explicit test/host modules; aliases of
 * an existing dlopen image share its single permanent reference. */
typedef struct ModulePin { void* library; char* path; } ModulePin;
static pthread_mutex_t modules_mutex = PTHREAD_MUTEX_INITIALIZER;
static ModulePin modules[4];
static void* gles_pin;
static void* pin_module(const char* path) {
  char* identity = path[0] == '/' ? realpath(path, NULL) : NULL;
  if (!identity) identity = strdup(path);
  if (!identity) return NULL;
  pthread_mutex_lock(&modules_mutex);
  size_t empty = 4;
  for (size_t index = 0; index < 4; ++index) {
    if (!modules[index].library) { if (empty == 4) empty = index; continue; }
    if (strcmp(modules[index].path, identity) == 0) {
      void* result = modules[index].library;
      pthread_mutex_unlock(&modules_mutex); free(identity); return result;
    }
  }
  if (empty == 4) { pthread_mutex_unlock(&modules_mutex); free(identity); return NULL; }
  void* library = dlopen(path, RTLD_NOW | RTLD_LOCAL);
  if (library) {
    for (size_t index = 0; index < 4; ++index) {
      if (modules[index].library == library) {
        /* Its permanent pin already protects Rust TLS callbacks. */
        dlclose(library); pthread_mutex_unlock(&modules_mutex); free(identity); return library;
      }
    }
    modules[empty] = (ModulePin){library, identity};
  } else free(identity);
  pthread_mutex_unlock(&modules_mutex);
  return library;
}
static void* pin_gles(void) {
  pthread_mutex_lock(&modules_mutex);
  if (!gles_pin) gles_pin = dlopen("libGLESv3.so", RTLD_NOW | RTLD_LOCAL);
  void* result = gles_pin;
  pthread_mutex_unlock(&modules_mutex);
  return result;
}

/* All replies are bounded UTF-8 bytes. NewStringUTF would corrupt supplementary
 * Unicode in Native diagnostics because it expects modified UTF-8. */
static jbyteArray bytes(JNIEnv* env, const char* value) {
  if (!value) value = "{\"ok\":false,\"code\":\"nativeError\",\"error\":\"Missing Native result.\"}";
  size_t length = strnlen(value, MAX_JSON + 1);
  if (length > MAX_JSON) {
    value = "{\"ok\":false,\"code\":\"limitExceeded\",\"error\":\"Native GPU result is too large.\"}";
    length = strlen(value);
  }
  jbyteArray result = (*env)->NewByteArray(env, (jsize)length);
  if (result) (*env)->SetByteArrayRegion(env, result, 0, (jsize)length, (const jbyte*)value);
  return result;
}
static jbyteArray error(JNIEnv* env, const char* code) {
  char json[256];
  (void)snprintf(json, sizeof(json), "{\"ok\":false,\"code\":\"%s\",\"error\":\"Android GPU operation could not complete.\"}", code);
  return bytes(env, json);
}
static jbyteArray egl_error(JNIEnv* env, Context* context) {
  EGLint code = eglGetError();
  if (code == EGL_CONTEXT_LOST) context->lost = 1;
  return error(env, context->lost ? "deviceLost" : "notReady");
}
static int ok(const char* json) {
  return json && strnlen(json, MAX_JSON + 1) <= MAX_JSON && strstr(json, "\"ok\":true") != NULL;
}
static uint64_t number(const char* json, const char* name) {
  char key[80];
  (void)snprintf(key, sizeof(key), "\"%s\":", name);
  const char* value = json ? strstr(json, key) : NULL;
  if (!value) return 0;
  value += strlen(key);
  if (*value < '0' || *value > '9') return 0;
  char* end = NULL;
  unsigned long long result = strtoull(value, &end, 10);
  return end && end != value && result <= INT64_MAX ? (uint64_t)result : 0;
}
static int feature(const char* json, const char* name) {
  char key[100];
  (void)snprintf(key, sizeof(key), "\"%s\":true", name);
  return json && strstr(json, key) != NULL;
}
static int load(void* library, const char* name, void* output, size_t length) {
  void* address = dlsym(library, name);
  if (!address || length != sizeof(address)) return 0;
  memcpy(output, &address, length);
  return 1;
}
static Context* find(jlong id) {
  Context* result = NULL;
  pthread_mutex_lock(&contexts_mutex);
  for (size_t index = 0; index < MAX_CONTEXTS; ++index) {
    Context* item = contexts[index];
    if (item && item->id == (uint64_t)id && pthread_equal(item->owner, pthread_self())) {
      result = item;
      break;
    }
  }
  pthread_mutex_unlock(&contexts_mutex);
  return result;
}
static void remove_context(Context* context) {
  pthread_mutex_lock(&contexts_mutex);
  for (size_t index = 0; index < MAX_CONTEXTS; ++index) {
    if (contexts[index] == context) contexts[index] = NULL;
  }
  pthread_mutex_unlock(&contexts_mutex);
}
static const void* procedure(void* user, const char* name) {
  Context* context = user;
  if (!pthread_equal(context->owner, pthread_self()) ||
      eglGetCurrentContext() != context->context || strncmp(name, "gl", 2) != 0) return NULL;
  __eglMustCastToProperFunctionPointerType found = eglGetProcAddress(name);
  const void* result = NULL;
  _Static_assert(sizeof(found) == sizeof(result), "unsupported EGL procedure pointer ABI");
  memcpy(&result, &found, sizeof(result));
  return result ? result : dlsym(context->gles, name);
}
static int32_t current(void* user, uint64_t id) {
  Context* context = user;
  return id == context->id && pthread_equal(context->owner, pthread_self()) &&
      !context->lost && eglGetCurrentDisplay() == context->display &&
      eglGetCurrentContext() == context->context;
}
static int park(Context* context) {
  if (context->lost || context->context == EGL_NO_CONTEXT) return 0;
  if (!eglMakeCurrent(context->display, context->parking, context->parking, context->context)) {
    if (eglGetError() == EGL_CONTEXT_LOST) context->lost = 1;
    return 0;
  }
  return 1;
}
static void detach_surface(Context* context) {
  if (context->surface != EGL_NO_SURFACE) {
    (void)park(context);
    (void)eglDestroySurface(context->display, context->surface);
    context->surface = EGL_NO_SURFACE;
  }
  if (context->window) {
    ANativeWindow_release(context->window);
    context->window = NULL;
  }
  context->width = context->height = 0;
}
static void dispose_context(Context* context) {
  if (context->presenter) {
    char command[192];
    if (park(context)) {
      (void)snprintf(command, sizeof(command), "{\"op\":\"release\",\"contextId\":%llu,\"deviceGeneration\":%llu}",
          (unsigned long long)context->id, (unsigned long long)context->generation);
      char* result = context->request(context->presenter, (const uint8_t*)command, strlen(command));
      int released = ok(result);
      context->free_string(result);
      if (!released) {
        static const char abandon[] = "{\"op\":\"abandon\"}";
        result = context->request(context->presenter, (const uint8_t*)abandon, sizeof(abandon) - 1);
        context->free_string(result);
      }
    } else {
      static const char abandon[] = "{\"op\":\"abandon\"}";
      char* result = context->request(context->presenter, (const uint8_t*)abandon, sizeof(abandon) - 1);
      context->free_string(result);
    }
    context->presenter = 0;
  }
  detach_surface(context);
  if (context->display != EGL_NO_DISPLAY) {
    (void)eglMakeCurrent(context->display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
    if (context->parking != EGL_NO_SURFACE) (void)eglDestroySurface(context->display, context->parking);
    if (context->context != EGL_NO_CONTEXT) (void)eglDestroyContext(context->display, context->context);
  }
  /* The default EGLDisplay may also belong to the Flutter engine. Never call
   * eglTerminate here: only this bridge's contexts/surfaces are owned. */
  /* Native/GLES images stay process-pinned for TLS destructor safety. */
  remove_context(context);
  free(context);
}

JNIEXPORT jbyteArray JNICALL Java_kr_rhwp_raster_RhwpGpuPlugin_nativeCreate(
    JNIEnv* env, jclass type, jstring library_path, jlong generation) {
  (void)type;
  if (!library_path || generation <= 0) return error(env, "invalidArgument");
  const char* path = (*env)->GetStringUTFChars(env, library_path, NULL);
  if (!path) return NULL;
  if (!*path || strlen(path) > 4096 || (path[0] != '/' && strcmp(path, "librhwp_native_ffi.so") != 0)) {
    (*env)->ReleaseStringUTFChars(env, library_path, path);
    return error(env, "invalidArgument");
  }
  Context* context = calloc(1, sizeof(*context));
  if (!context) { (*env)->ReleaseStringUTFChars(env, library_path, path); return error(env, "backpressure"); }
  context->owner = pthread_self(); context->generation = (uint64_t)generation;
  context->display = EGL_NO_DISPLAY; context->context = EGL_NO_CONTEXT;
  context->parking = context->surface = EGL_NO_SURFACE;
  context->library = pin_module(path);
  (*env)->ReleaseStringUTFChars(env, library_path, path);
  Capabilities capabilities = NULL;
  if (!context->library ||
      !load(context->library, "rhwp_gl_presenter_create", &context->create, sizeof(context->create)) ||
      !load(context->library, "rhwp_gl_presenter_request", &context->request, sizeof(context->request)) ||
      !load(context->library, "rhwp_presentation_request", &context->metadata, sizeof(context->metadata)) ||
      !load(context->library, "rhwp_string_free", &context->free_string, sizeof(context->free_string)) ||
      !load(context->library, "rhwp_session_capabilities", &capabilities, sizeof(capabilities))) {
    dispose_context(context); return error(env, "unsupported");
  }
  char* caps = capabilities();
  int enabled = caps && strnlen(caps, MAX_JSON + 1) <= MAX_JSON &&
      feature(caps, "hostFboRendering") && feature(caps, "workerRenderSnapshots") &&
      feature(caps, "crossThreadHandles") && feature(caps, "fullStampChecks");
  context->free_string(caps);
  if (!enabled) { dispose_context(context); return error(env, "featureDisabled"); }
  pthread_mutex_lock(&contexts_mutex);
  for (size_t index = 0; index < MAX_CONTEXTS && next_context <= INT64_MAX; ++index) {
    if (contexts[index]) continue;
    context->id = next_context++;
    contexts[index] = context;
    break;
  }
  pthread_mutex_unlock(&contexts_mutex);
  if (!context->id) { dispose_context(context); return error(env, "backpressure"); }
  context->gles = pin_gles();
  context->display = eglGetDisplay(EGL_DEFAULT_DISPLAY);
  if (!context->gles || context->display == EGL_NO_DISPLAY ||
      !eglInitialize(context->display, NULL, NULL) || !eglBindAPI(EGL_OPENGL_ES_API)) {
    dispose_context(context); return error(env, "backendUnavailable");
  }
  EGLint attributes[] = {EGL_SURFACE_TYPE, EGL_WINDOW_BIT | EGL_PBUFFER_BIT,
      EGL_RENDERABLE_TYPE, EGL_OPENGL_ES3_BIT_KHR, EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8,
      EGL_BLUE_SIZE, 8, EGL_ALPHA_SIZE, 8, EGL_DEPTH_SIZE, 0, EGL_STENCIL_SIZE, 8,
      EGL_SAMPLE_BUFFERS, 0, EGL_SAMPLES, 0, EGL_NONE};
  const EGLint colors[] = {EGL_RED_SIZE, EGL_GREEN_SIZE, EGL_BLUE_SIZE, EGL_ALPHA_SIZE};
  for (size_t attempt = 0; attempt < 2 && !context->config; ++attempt) {
    EGLConfig candidates[64];
    EGLint count = 0;
    if (attempt) attributes[15] = 0;
    if (!eglChooseConfig(context->display, attributes, candidates, 64, &count)) continue;
    for (EGLint index = 0; index < count && index < 64; ++index) {
      int exact = 1;
      for (size_t color = 0; color < sizeof(colors) / sizeof(colors[0]); ++color) {
        EGLint bits = 0;
        if (!eglGetConfigAttrib(context->display, candidates[index], colors[color], &bits) || bits != 8) exact = 0;
      }
      EGLint samples = 0, stencil = 0;
      if (!eglGetConfigAttrib(context->display, candidates[index], EGL_STENCIL_SIZE, &stencil) ||
          !eglGetConfigAttrib(context->display, candidates[index], EGL_SAMPLES, &samples) || samples != 0 ||
          (stencil != 0 && stencil != 8)) exact = 0;
      if (exact) { context->config = candidates[index]; context->stencil = stencil; break; }
    }
  }
  if (!context->config) { dispose_context(context); return error(env, "backendUnavailable"); }
  const EGLint context_attributes[] = {EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE};
  context->context = eglCreateContext(context->display, context->config, EGL_NO_CONTEXT, context_attributes);
  const EGLint parking_attributes[] = {EGL_WIDTH, 1, EGL_HEIGHT, 1, EGL_NONE};
  context->parking = eglCreatePbufferSurface(context->display, context->config, parking_attributes);
  if (context->context == EGL_NO_CONTEXT || context->parking == EGL_NO_SURFACE || !park(context)) {
    dispose_context(context); return error(env, "backendUnavailable");
  }
  static const char config[] = "{\"maxPixels\":8388608,\"maxPages\":4,\"maxTargetBytes\":33554432,"
      "\"maxScratchBytes\":33554432,\"resourceCacheBytes\":16777216}";
  char* result = context->create(context->id, context->generation, procedure, current, context,
      (const uint8_t*)config, sizeof(config) - 1);
  context->presenter = ok(result) ? number(result, "presenter") : 0;
  if (!context->presenter) {
    jbyteArray reply = bytes(env, result);
    context->free_string(result); dispose_context(context); return reply;
  }
  size_t length = strlen(result) + 160;
  char* reply = malloc(length);
  if (!reply) { context->free_string(result); dispose_context(context); return error(env, "backpressure"); }
  (void)snprintf(reply, length, "{\"ok\":true,\"handle\":%llu,\"contextId\":%llu,\"stencilBits\":%d,\"native\":%s}",
      (unsigned long long)context->id, (unsigned long long)context->id, context->stencil, result);
  jbyteArray output = bytes(env, reply);
  free(reply); context->free_string(result);
  if (!output || (*env)->ExceptionCheck(env)) dispose_context(context);
  return output;
}

JNIEXPORT jbyteArray JNICALL Java_kr_rhwp_raster_RhwpGpuPlugin_nativeAttach(
    JNIEnv* env, jclass type, jlong handle, jobject surface, jint width, jint height) {
  (void)type;
  Context* context = find(handle);
  if (!context) return error(env, "invalidHandle");
  if (context->lost) return error(env, "deviceLost");
  if (width < 1 || height < 1 || width > 4096 || height > 4096 ||
      (uint64_t)width * height > 8u * 1024u * 1024u) return error(env, "targetTooLarge");
  detach_surface(context);
  if (context->lost) return error(env, "deviceLost");
  if (!surface) return bytes(env, "{\"ok\":true,\"attached\":false}");
  ANativeWindow* window = ANativeWindow_fromSurface(env, surface);
  if ((*env)->ExceptionCheck(env)) { (*env)->ExceptionClear(env); return error(env, "notReady"); }
  if (!window) return error(env, "notReady");
  context->window = window;
  EGLint format = 0;
  if (!eglGetConfigAttrib(context->display, context->config, EGL_NATIVE_VISUAL_ID, &format) ||
      ANativeWindow_setBuffersGeometry(window, width, height, format) != 0) {
    detach_surface(context); return error(env, "notReady");
  }
  context->surface = eglCreateWindowSurface(context->display, context->config, (EGLNativeWindowType)window, NULL);
  if (context->surface == EGL_NO_SURFACE ||
      !eglMakeCurrent(context->display, context->surface, context->surface, context->context)) {
    jbyteArray reply = egl_error(env, context); detach_surface(context); return reply;
  }
  EGLint actual_width = 0, actual_height = 0;
  if (!eglQuerySurface(context->display, context->surface, EGL_WIDTH, &actual_width) ||
      !eglQuerySurface(context->display, context->surface, EGL_HEIGHT, &actual_height) ||
      actual_width != width || actual_height != height) {
    detach_surface(context); return error(env, "notReady");
  }
  context->width = width; context->height = height;
  return bytes(env, "{\"ok\":true,\"attached\":true}");
}

JNIEXPORT jbyteArray JNICALL Java_kr_rhwp_raster_RhwpGpuPlugin_nativeRequest(
    JNIEnv* env, jclass type, jlong handle, jstring json, jboolean metadata) {
  (void)type;
  Context* context = find(handle);
  if (!context) return error(env, "invalidHandle");
  if (!json) return error(env, "invalidArgument");
  if (!metadata && context->lost) return error(env, "deviceLost");
  jsize length = (*env)->GetStringUTFLength(env, json);
  if (length < 1 || (size_t)length > MAX_JSON) return error(env, "limitExceeded");
  const char* input = (*env)->GetStringUTFChars(env, json, NULL);
  if (!input) return NULL;
  if (!metadata) {
    int render = strstr(input, "\"render\"") != NULL;
    if (render && (context->surface == EGL_NO_SURFACE || number(input, "width") != (uint64_t)context->width ||
        number(input, "height") != (uint64_t)context->height)) {
      (*env)->ReleaseStringUTFChars(env, json, input);
      return error(env, "notReady");
    }
    EGLSurface target = context->surface == EGL_NO_SURFACE ? context->parking : context->surface;
    if (!eglMakeCurrent(context->display, target, target, context->context)) {
      (*env)->ReleaseStringUTFChars(env, json, input);
      return egl_error(env, context);
    }
  }
  char* result = metadata ? context->metadata((const uint8_t*)input, (size_t)length)
      : context->request(context->presenter, (const uint8_t*)input, (size_t)length);
  (*env)->ReleaseStringUTFChars(env, json, input);
  jbyteArray output = bytes(env, result);
  context->free_string(result);
  return output;
}
/* P89 metadata is explicitly cross-thread and independent of EGL ownership.
 * This remains usable to finish snapshot retirement after engine/GL teardown. */
JNIEXPORT jbyteArray JNICALL Java_kr_rhwp_raster_RhwpGpuPlugin_nativeMetadata(
    JNIEnv* env, jclass type, jstring library_path, jstring json) {
  (void)type;
  if (!library_path || !json) return error(env, "invalidArgument");
  const char* path = (*env)->GetStringUTFChars(env, library_path, NULL);
  if (!path) return NULL;
  if (!*path || strlen(path) > 4096 || (path[0] != '/' && strcmp(path, "librhwp_native_ffi.so") != 0)) {
    (*env)->ReleaseStringUTFChars(env, library_path, path);
    return error(env, "invalidArgument");
  }
  void* library = pin_module(path);
  (*env)->ReleaseStringUTFChars(env, library_path, path);
  Metadata request = NULL;
  FreeString free_string = NULL;
  if (!library || !load(library, "rhwp_presentation_request", &request, sizeof(request)) ||
      !load(library, "rhwp_string_free", &free_string, sizeof(free_string))) return error(env, "unsupported");
  jsize length = (*env)->GetStringUTFLength(env, json);
  if (length < 1 || (size_t)length > MAX_JSON) return error(env, "limitExceeded");
  const char* input = (*env)->GetStringUTFChars(env, json, NULL);
  if (!input) return NULL;
  char* result = request((const uint8_t*)input, (size_t)length);
  (*env)->ReleaseStringUTFChars(env, json, input);
  jbyteArray output = bytes(env, result);
  free_string(result);
  return output;
}
JNIEXPORT jbyteArray JNICALL Java_kr_rhwp_raster_RhwpGpuPlugin_nativeSwap(
    JNIEnv* env, jclass type, jlong handle) {
  (void)type;
  Context* context = find(handle);
  if (!context) return error(env, "invalidHandle");
  if (context->lost) return error(env, "deviceLost");
  if (context->surface == EGL_NO_SURFACE || !current(context, context->id)) return error(env, "notReady");
  if (!eglSwapBuffers(context->display, context->surface)) return egl_error(env, context);
  return bytes(env, "{\"ok\":true,\"posted\":true}");
}
JNIEXPORT jboolean JNICALL Java_kr_rhwp_raster_RhwpGpuPlugin_nativeClose(
    JNIEnv* env, jclass type, jlong handle) {
  (void)env; (void)type;
  Context* context = find(handle);
  if (!context) return JNI_FALSE;
  dispose_context(context);
  return JNI_TRUE;
}
