#ifndef RHWP_FLUTTER_ANDROID_RASTER_H
#define RHWP_FLUTTER_ANDROID_RASTER_H

#include <stddef.h>
#include <stdint.h>

/* The callback stays on the Native owner thread and consumes no ownership. */
typedef int (*RhwpRasterCopy)(void* source, uint8_t* bytes, size_t length);
int rhwp_android_raster_available(void);
int rhwp_android_raster_store(void* owner, uint32_t width, uint32_t height,
    uint32_t stride, size_t length, RhwpRasterCopy copy, void* source, uint64_t* tile);
void rhwp_android_raster_release(uint64_t tile);
void rhwp_android_raster_release_owner(void* owner);

#endif
