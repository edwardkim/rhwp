#include "android_raster.h"

#include <android/bitmap.h>
#include <jni.h>
#include <limits.h>
#include <pthread.h>
#include <stdlib.h>
#include <string.h>

#define MAX_TILES 128u
#define MAX_TILE_BYTES (16u * 1024u * 1024u)
#define MAX_RASTER_BYTES (64u * 1024u * 1024u)
#define MAX_DIMENSION 16384u

typedef struct RasterTile {
  uint64_t id;
  void* owner;
  jobject bitmap;
  size_t bytes;
} RasterTile;

static pthread_mutex_t raster_mutex = PTHREAD_MUTEX_INITIALIZER;
static JavaVM* raster_vm;
static jclass bitmap_class;
static jobject bitmap_config;
static jmethodID create_bitmap;
static jmethodID set_density;
static jmethodID set_premultiplied;
static RasterTile tiles[MAX_TILES];
static size_t raster_bytes;
static uint64_t next_tile = 1;

static JNIEnv* environment(int* attached) {
  *attached = 0;
  pthread_mutex_lock(&raster_mutex);
  JavaVM* vm = raster_vm;
  pthread_mutex_unlock(&raster_mutex);
  if (!vm) return NULL;
  JNIEnv* env = NULL;
  jint status = (*vm)->GetEnv(vm, (void**)&env, JNI_VERSION_1_6);
  if (status == JNI_EDETACHED) {
#if defined(__ANDROID_API__)
    if ((*vm)->AttachCurrentThread(vm, &env, NULL) != JNI_OK) return NULL;
#else
    if ((*vm)->AttachCurrentThread(vm, (void**)&env, NULL) != JNI_OK) return NULL;
#endif
    *attached = 1;
  } else if (status != JNI_OK) return NULL;
  return env;
}

static int clear_exception(JNIEnv* env) {
  if (!(*env)->ExceptionCheck(env)) return 0;
  (*env)->ExceptionClear(env);
  return 1;
}

static void detach(int attached) {
  if (attached) (*raster_vm)->DetachCurrentThread(raster_vm);
}

JNIEXPORT jint JNICALL JNI_OnLoad(JavaVM* vm, void* reserved) {
  (void)reserved;
  JNIEnv* env = NULL;
  if ((*vm)->GetEnv(vm, (void**)&env, JNI_VERSION_1_6) != JNI_OK) return JNI_ERR;
  jclass local_bitmap = (*env)->FindClass(env, "android/graphics/Bitmap");
  jclass local_config = (*env)->FindClass(env, "android/graphics/Bitmap$Config");
  if (!local_bitmap || !local_config || clear_exception(env)) return JNI_ERR;
  jfieldID config_field = (*env)->GetStaticFieldID(env, local_config, "ARGB_8888", "Landroid/graphics/Bitmap$Config;");
  jmethodID create = (*env)->GetStaticMethodID(env, local_bitmap, "createBitmap", "(IILandroid/graphics/Bitmap$Config;)Landroid/graphics/Bitmap;");
  jmethodID density = (*env)->GetMethodID(env, local_bitmap, "setDensity", "(I)V");
  jmethodID premultiplied = (*env)->GetMethodID(env, local_bitmap, "setPremultiplied", "(Z)V");
  if (!config_field || !create || !density || !premultiplied || clear_exception(env)) return JNI_ERR;
  jobject config = (*env)->GetStaticObjectField(env, local_config, config_field);
  jclass global_bitmap = (jclass)(*env)->NewGlobalRef(env, local_bitmap);
  jobject global_config = config ? (*env)->NewGlobalRef(env, config) : NULL;
  if (!global_bitmap || !global_config || clear_exception(env)) {
    if (global_bitmap) (*env)->DeleteGlobalRef(env, global_bitmap);
    if (global_config) (*env)->DeleteGlobalRef(env, global_config);
    return JNI_ERR;
  }
  pthread_mutex_lock(&raster_mutex);
  bitmap_class = global_bitmap;
  bitmap_config = global_config;
  create_bitmap = create;
  set_density = density;
  set_premultiplied = premultiplied;
  raster_vm = vm;
  pthread_mutex_unlock(&raster_mutex);
  return JNI_VERSION_1_6;
}

int rhwp_android_raster_available(void) {
  pthread_mutex_lock(&raster_mutex);
  int ready = raster_vm != NULL;
  pthread_mutex_unlock(&raster_mutex);
  return ready;
}

static int reserve(void* owner, size_t bytes, uint64_t* tile) {
  int status = -4;
  pthread_mutex_lock(&raster_mutex);
  if (bytes <= MAX_RASTER_BYTES - raster_bytes && next_tile <= INT64_MAX) {
    for (size_t i = 0; i < MAX_TILES; ++i) {
      if (tiles[i].id) continue;
      uint64_t id = next_tile++;
      tiles[i] = (RasterTile){.id = id, .owner = owner, .bytes = bytes};
      raster_bytes += bytes;
      *tile = id;
      status = 0;
      break;
    }
  }
  pthread_mutex_unlock(&raster_mutex);
  return status;
}

static int resize_reservation(uint64_t tile, size_t bytes) {
  int status = -4;
  pthread_mutex_lock(&raster_mutex);
  for (size_t i = 0; i < MAX_TILES; ++i) {
    if (tiles[i].id != tile) continue;
    size_t previous = tiles[i].bytes;
    if (bytes <= MAX_RASTER_BYTES - (raster_bytes - previous)) {
      tiles[i].bytes = bytes;
      raster_bytes = raster_bytes - previous + bytes;
      status = 0;
    }
    break;
  }
  pthread_mutex_unlock(&raster_mutex);
  return status;
}

static void release_with_environment(JNIEnv* env, uint64_t tile) {
  if (!tile) return;
  pthread_mutex_lock(&raster_mutex);
  for (size_t i = 0; i < MAX_TILES; ++i) {
    if (tiles[i].id != tile) continue;
    jobject bitmap = tiles[i].bitmap;
    raster_bytes -= tiles[i].bytes;
    tiles[i] = (RasterTile){0};
    /* A queued scene owns a separate Java reference. Its GPU work must be
     * allowed to finish without Bitmap.recycle invalidating its pixels. */
    if (bitmap) (*env)->DeleteGlobalRef(env, bitmap);
    break;
  }
  pthread_mutex_unlock(&raster_mutex);
}

void rhwp_android_raster_release(uint64_t tile) {
  int attached;
  JNIEnv* env = environment(&attached);
  if (!env) return;
  release_with_environment(env, tile);
  detach(attached);
}

void rhwp_android_raster_release_owner(void* owner) {
  int attached;
  JNIEnv* env = environment(&attached);
  if (!env) return;
  pthread_mutex_lock(&raster_mutex);
  for (size_t i = 0; i < MAX_TILES; ++i) {
    if (!tiles[i].id || tiles[i].owner != owner) continue;
    jobject bitmap = tiles[i].bitmap;
    raster_bytes -= tiles[i].bytes;
    tiles[i] = (RasterTile){0};
    if (bitmap) (*env)->DeleteGlobalRef(env, bitmap);
  }
  pthread_mutex_unlock(&raster_mutex);
  detach(attached);
}

int rhwp_android_raster_store(void* owner, uint32_t width, uint32_t height,
    uint32_t stride, size_t length, RhwpRasterCopy copy, void* source, uint64_t* tile) {
  if (!owner || !copy || !tile || !width || !height || width > MAX_DIMENSION || height > MAX_DIMENSION ||
      stride < (uint64_t)width * 4 || length != (uint64_t)stride * height || length > MAX_TILE_BYTES) return -1;
  *tile = 0;
  int attached;
  JNIEnv* env = environment(&attached);
  if (!env) return -7;
  uint64_t id = 0;
  int status = reserve(owner, (size_t)width * height * 4, &id);
  if (status) { detach(attached); return status; }
  jobject bitmap = (*env)->CallStaticObjectMethod(env, bitmap_class, create_bitmap, (jint)width, (jint)height, bitmap_config);
  if (clear_exception(env) || !bitmap) { status = -4; goto done; }
  (*env)->CallVoidMethod(env, bitmap, set_density, 0);
  if (clear_exception(env)) { status = -7; goto done; }
  (*env)->CallVoidMethod(env, bitmap, set_premultiplied, JNI_TRUE);
  if (clear_exception(env)) { status = -7; goto done; }
  AndroidBitmapInfo info = {0};
  if (AndroidBitmap_getInfo(env, bitmap, &info) != ANDROID_BITMAP_RESULT_SUCCESS ||
      info.format != ANDROID_BITMAP_FORMAT_RGBA_8888 || info.width != width || info.height != height ||
      info.stride < (uint64_t)width * 4 || (uint64_t)info.stride * height > MAX_TILE_BYTES) {
    clear_exception(env); status = -7; goto done;
  }
  status = resize_reservation(id, (size_t)info.stride * height);
  if (status) goto done;
  void* pixels = NULL;
  if (AndroidBitmap_lockPixels(env, bitmap, &pixels) != ANDROID_BITMAP_RESULT_SUCCESS || !pixels) {
    clear_exception(env); status = -7; goto done;
  }
  if (info.stride == stride) {
    status = copy(source, pixels, length) ? 0 : -5;
  } else {
    uint8_t* packed = malloc(length);
    status = packed ? (copy(source, packed, length) ? 0 : -5) : -4;
    if (!status) {
      memset(pixels, 0, (size_t)info.stride * height);
      for (uint32_t y = 0; y < height; ++y)
        memcpy((uint8_t*)pixels + (size_t)y * info.stride, packed + (size_t)y * stride, (size_t)width * 4);
    }
    free(packed);
  }
  if (AndroidBitmap_unlockPixels(env, bitmap) != ANDROID_BITMAP_RESULT_SUCCESS) { clear_exception(env); status = -7; }
  if (!status) {
    jobject global = (*env)->NewGlobalRef(env, bitmap);
    if (clear_exception(env) || !global) { status = -4; goto done; }
    pthread_mutex_lock(&raster_mutex);
    for (size_t i = 0; i < MAX_TILES; ++i) {
      if (tiles[i].id == id) { tiles[i].bitmap = global; global = NULL; break; }
    }
    pthread_mutex_unlock(&raster_mutex);
    if (global) { (*env)->DeleteGlobalRef(env, global); status = -7; }
  }
 done:
  if (bitmap) (*env)->DeleteLocalRef(env, bitmap);
  if (status) release_with_environment(env, id);
  else *tile = id;
  detach(attached);
  return status;
}

JNIEXPORT jobject JNICALL Java_kr_rhwp_raster_RhwpRasterPlugin_nativeGetTile(JNIEnv* env, jclass type, jlong id) {
  (void)type;
  jobject result = NULL;
  pthread_mutex_lock(&raster_mutex);
  for (size_t i = 0; i < MAX_TILES; ++i) {
    if (tiles[i].id == (uint64_t)id && tiles[i].bitmap) {
      result = (*env)->NewLocalRef(env, tiles[i].bitmap);
      break;
    }
  }
  pthread_mutex_unlock(&raster_mutex);
  return result;
}

JNIEXPORT void JNICALL Java_kr_rhwp_raster_RhwpRasterPlugin_nativeReleaseTiles(JNIEnv* env, jclass type, jlongArray ids) {
  (void)type;
  if (!ids) return;
  jsize length = (*env)->GetArrayLength(env, ids);
  for (jsize offset = 0; offset < length; offset += 64) {
    jlong batch[64];
    jsize count = length - offset < 64 ? length - offset : 64;
    (*env)->GetLongArrayRegion(env, ids, offset, count, batch);
    if ((*env)->ExceptionCheck(env)) return;
    for (jsize i = 0; i < count; ++i) release_with_environment(env, (uint64_t)batch[i]);
  }
}
