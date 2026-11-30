#define _POSIX_C_SOURCE 200809L
#include "owner_dispatcher.h"
#include "android_raster.h"
#include <android/bitmap.h>
#include <jni.h>
#include <stdint.h>
#include <string.h>
#include <time.h>

int AndroidBitmap_getInfo(JNIEnv* env, jobject bitmap, AndroidBitmapInfo* info) {
  jclass type = (*env)->GetObjectClass(env, bitmap);
  info->width = (uint32_t)(*env)->GetIntField(env, bitmap, (*env)->GetFieldID(env, type, "width", "I"));
  info->height = (uint32_t)(*env)->GetIntField(env, bitmap, (*env)->GetFieldID(env, type, "height", "I"));
  info->stride = (uint32_t)(*env)->GetIntField(env, bitmap, (*env)->GetFieldID(env, type, "stride", "I"));
  info->format = ANDROID_BITMAP_FORMAT_RGBA_8888;
  (*env)->DeleteLocalRef(env, type);
  return 0;
}
int AndroidBitmap_lockPixels(JNIEnv* env, jobject bitmap, void** pixels) {
  jclass type = (*env)->GetObjectClass(env, bitmap);
  jobject bytes = (*env)->GetObjectField(env, bitmap, (*env)->GetFieldID(env, type, "pixels", "Ljava/nio/ByteBuffer;"));
  *pixels = (*env)->GetDirectBufferAddress(env, bytes);
  (*env)->DeleteLocalRef(env, bytes);
  (*env)->DeleteLocalRef(env, type);
  return *pixels ? 0 : -1;
}
int AndroidBitmap_unlockPixels(JNIEnv* env, jobject bitmap) { (void)env; (void)bitmap; return 0; }

static int pattern(void* source, uint8_t* bytes, size_t length) {
  if (source) return 0;
  for (size_t i = 0; i < length; ++i) bytes[i] = (uint8_t)(i % 251);
  return 1;
}
JNIEXPORT jlong JNICALL Java_kr_rhwp_raster_RhwpRasterPlugin_nativeStore(JNIEnv* env, jclass type,
    jint width, jint height, jint stride, jboolean fail) {
  (void)env; (void)type;
  uint64_t tile = 0;
  (void)rhwp_android_raster_store((void*)1, (uint32_t)width, (uint32_t)height, (uint32_t)stride,
      (size_t)(uint32_t)stride * (uint32_t)height, pattern, fail ? (void*)1 : NULL, &tile);
  return (jlong)tile;
}
JNIEXPORT void JNICALL Java_kr_rhwp_raster_RhwpRasterPlugin_nativeReleaseOwner(JNIEnv* env, jclass type) {
  (void)env; (void)type; rhwp_android_raster_release_owner((void*)1);
}
static void pause_test(void) { struct timespec delay = {0, 1000000}; nanosleep(&delay, NULL); }
static RhwpFlutterReply* take(RhwpFlutterOwner* owner) {
  for (int i = 0; i < 5000; ++i) {
    RhwpFlutterReply* reply = rhwp_flutter_owner_poll(owner);
    if (reply) return reply;
    pause_test();
  }
  return NULL;
}
JNIEXPORT jlong JNICALL Java_kr_rhwp_raster_RhwpRasterPlugin_nativeOwner(JNIEnv* env, jclass type, jstring library) {
  (void)type;
  const char* path = (*env)->GetStringUTFChars(env, library, NULL);
  RhwpFlutterOwner* owner = rhwp_flutter_owner_create(path);
  (*env)->ReleaseStringUTFChars(env, library, path);
  if (!owner) return 0;
  RhwpFlutterReply* reply = take(owner);
  if (!reply) return 0;
  rhwp_flutter_reply_free(owner, reply);
  return (jlong)(uintptr_t)owner;
}
static int submit_take(RhwpFlutterOwner* owner, uint64_t serial, int op, const char* json, uint64_t buffer, size_t length) {
  if (rhwp_flutter_owner_submit(owner, serial, op, (const uint8_t*)json, json ? strlen(json) : 0,
      NULL, 0, buffer, length)) return 0;
  RhwpFlutterReply* reply = take(owner);
  if (!reply) return 0;
  int ok = !reply->error;
  rhwp_flutter_reply_free(owner, reply);
  return ok;
}
JNIEXPORT jlong JNICALL Java_kr_rhwp_raster_RhwpRasterPlugin_nativeOwnerTile(JNIEnv* env, jclass type,
    jlong handle, jboolean claim) {
  (void)env; (void)type;
  RhwpFlutterOwner* owner = (RhwpFlutterOwner*)(uintptr_t)handle;
  if (!submit_take(owner, 1, 2, "{\"op\":\"workerCreate\"}", 0, 0) ||
      !submit_take(owner, 2, 3, NULL, 11, 0)) return 0;
  const char* json = "{\"width\":4,\"height\":4,\"stride\":16}";
  if (rhwp_flutter_owner_submit(owner, 3, 7, (const uint8_t*)json, strlen(json), NULL, 0, 42, 64)) return 0;
  RhwpFlutterReply* reply = take(owner);
  if (!reply) return 0;
  uint64_t id = reply->raster_tile;
  if (claim) {
    if (rhwp_flutter_reply_claim_raster_tile(owner, reply) != id ||
        rhwp_flutter_reply_claim_raster_tile(owner, reply) != 0) id = 0;
  }
  rhwp_flutter_reply_free(owner, reply);
  return (jlong)id;
}
JNIEXPORT jboolean JNICALL Java_kr_rhwp_raster_RhwpRasterPlugin_nativeCloseOwner(JNIEnv* env, jclass type, jlong handle) {
  (void)env; (void)type;
  RhwpFlutterOwner* owner = (RhwpFlutterOwner*)(uintptr_t)handle;
  rhwp_flutter_owner_close(owner);
  for (int i = 0; i < 5000; ++i) {
    RhwpFlutterReply* reply;
    while ((reply = rhwp_flutter_owner_poll(owner))) rhwp_flutter_reply_free(owner, reply);
    if (rhwp_flutter_owner_finished(owner)) return rhwp_flutter_owner_destroy(owner) == 0;
    pause_test();
  }
  return JNI_FALSE;
}
