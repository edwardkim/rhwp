// Included once by RhwpMetalPlugin.mm so both backends use the same Native
// loader, bounded request parser, snapshot leases and full-stamp generation gate.
#import <QuartzCore/CAMetalLayer.h>
#import <QuartzCore/CATransaction.h>
#if TARGET_OS_IOS
#import <UIKit/UIKit.h>
typedef UIView RhwpPlatformView;
static NSString* const kMetalChannel = @"rhwp_native/metal_view_ios";
static NSString* const kMetalViewBackend = @"uikitMetalLayer";
#else
#import <AppKit/NSAnimationContext.h>
typedef NSView RhwpPlatformView;
static NSString* const kMetalChannel = @"rhwp_native/metal_view_macos";
static NSString* const kMetalViewBackend = @"appkitMetalLayer";
#endif
#include "MetalViewLifecycle.hpp"
#include "MetalTileGroup.hpp"
#include <chrono>

namespace {
using rhwp::metal::DrawableLifecycle;
// Platform-channel visibility changes do not run inside Flutter's compositor
// transaction. Keep this owned view's AppKit and Core Animation mutations
// immediate even when an ambient caller enables implicit animation.
class ScopedMetalViewAnimations {
 public:
  ScopedMetalViewAnimations() {
#if !TARGET_OS_IOS
    [NSAnimationContext beginGrouping];
    [NSAnimationContext currentContext].duration = 0;
    [NSAnimationContext currentContext].allowsImplicitAnimation = NO;
#endif
    [CATransaction begin];
    [CATransaction setDisableActions:YES];
  }
  ~ScopedMetalViewAnimations() {
    [CATransaction commit];
#if !TARGET_OS_IOS
    [NSAnimationContext endGrouping];
#endif
  }
  ScopedMetalViewAnimations(const ScopedMetalViewAnimations&) = delete;
  ScopedMetalViewAnimations& operator=(const ScopedMetalViewAnimations&) = delete;
};
struct MetalViewState {
  explicit MetalViewState(std::shared_ptr<State> owner) : owner(std::move(owner)) {}
  std::shared_ptr<State> owner;
  // Set once before either group owner starts; no owning cycle.
  std::weak_ptr<MetalViewState> tilePeer;
  // All fields below are serialized by owner->mutex. AppKit mutations stay on main.
  __strong CAMetalLayer* layer = nil;
  __weak RhwpPlatformView* view = nil;
  __strong id<MTLDevice> device = nil;
  DrawableLifecycle flow;
  rhwp::metal::VisibilityGate visibility;
  std::shared_ptr<Job> displayed;
  bool bound = false, layerReady = false, layerDetached = false;
  uint64_t viewIdentifier = 0, drawableTimeouts = 0, sizeMismatches = 0;
  uint64_t renderedSequence = 0;
  Stamp renderedStamp;
  rhwp::metrics::CacheMetrics cacheMetrics;
  uint32_t drawableWidth = 0, drawableHeight = 0;
  double drawableDeviceScale = 0;
};
struct MetalViewReceipt { __strong NSDictionary* status = nil; };
std::atomic<uint64_t> nextMetalViewHandle{1};
NSString* MetalModulePath(id input) {
  if (![input isKindOfClass:[NSString class]]) return nil;
#if TARGET_OS_IOS
  return [input length] == 0 ? @"" : nil;
#else
  return [input isAbsolutePath] && [input length] <= 4096 ? [input stringByResolvingSymlinksInPath] : nil;
#endif
}
NSDictionary* MetalViewLimits() {
  return @{@"backend":kMetalViewBackend,@"presentationKind":@"nativeView",@"maxViews":@2,
    @"maximumDrawableCount":@3,@"maxTargetBytes":@(kMaxFrameBytes),
    @"continuousPresentationSupported":@YES,@"drawableReuseManagedByCoreAnimation":@YES,
    @"consumerGpuCompletionVerified":@NO,@"wholeFrameReadbacks":@0,
    @"nativeCoverSupported":@YES,@"nativeCoverRequired":@YES,
    @"closeAcknowledgementRequired":@YES,@"maxRetainedCloseRecords":@2,@"maxClosedReceipts":@2,
    @"tileGroups":@YES,@"sharedSnapshotLeases":@YES,@"maxTileGroupTiles":@2,@"maxTileGroupSnapshots":@4,
    @"maxTileGroups":@1,@"maxRetainedSnapshotIdsPerOwner":@32,
    @"cacheTrim":@YES,@"experimental":@YES,@"requiresTargetQualification":@YES};
}
bool MetalJobCurrent(const std::shared_ptr<NativeApi>& api, const std::shared_ptr<Job>& job) {
  NSDictionary* checked = api->read(api->checkFrame(
      reinterpret_cast<const uint8_t*>(job->frameCheck.data()), job->frameCheck.size()));
  return [checked[@"ok"] boolValue] && [checked[@"current"] boolValue];
}
bool MetalProducerComplete(NSDictionary* result, const Job& job, uint64_t generation) {
  NSDictionary* frame = result[@"frame"];
  return [result[@"ok"] boolValue] && [frame isKindOfClass:[NSDictionary class]] &&
    [frame[@"stamp"] isEqual:StampValue(job.stamp)] &&
    [frame[@"target"][@"width"] longLongValue] == job.width &&
    [frame[@"target"][@"height"] longLongValue] == job.height &&
    [frame[@"target"][@"deviceGeneration"] unsignedLongLongValue] == generation &&
    [frame[@"pixelFormat"] isEqual:@"bgra8UnormPremultiplied"] &&
    [frame[@"colorSpace"] isEqual:@"srgb"] && [frame[@"alpha"] isEqual:@"premultiplied"] &&
    [frame[@"origin"] isEqual:@"topLeft"] && [frame[@"backend"] isEqual:@"metalGanesh"] &&
    [frame[@"wholeFrameReadbacks"] unsignedLongLongValue] == 0 && [frame[@"producerGpuComplete"] boolValue];
}
void RetryMetalViewJob(const std::shared_ptr<MetalViewState>& view, const std::shared_ptr<Job>& job) {
  auto state = view->owner;
  std::unique_lock<std::mutex> lock(state->mutex);
  state->inFlight = false;
  if (!state->closed && !state->pending && state->gate.current(job->sequence, job->stamp)) state->pending = job;
  state->changed.wait_for(lock, std::chrono::milliseconds(100), [&] {return state->closed || state->pending != job;});
}
// An unreadable Native completion must not destroy its presenter/TLS owner or
// drawable. This sleeping owner retains at most one target and one of the two
// process-wide producer slots until process exit, rather than guessing a fence.
[[noreturn]] void QuarantineMetalView(const std::shared_ptr<MetalViewState>& view,
                                    const std::shared_ptr<Job>& job,
                                    id<CAMetalDrawable> drawable, id<MTLCommandQueue> queue, CAMetalLayer* layer, NSString* error) {
  auto state = view->owner;
  __attribute__((objc_precise_lifetime)) NSArray* heldResources = @[drawable, queue, queue.device, layer];
  auto heldJob = job;
  state->fail(error);
  state->close();
  std::unique_lock<std::mutex> lock(state->mutex);
  view->flow.unknown_failure(job->sequence);
  // Keep these strong references on the live producer stack. No callback or
  // close message can acknowledge uncertain GPU work on this branch.
  (void)heldResources;
  (void)heldJob;
  state->changed.wait(lock, [] {return false;});
  std::terminate();
}
void StopMetalView(std::shared_ptr<MetalViewState> view);
void UpdateMetalViewGeometry(const std::shared_ptr<MetalViewState>& view);
void CoverMetalViews(const std::shared_ptr<MetalViewState>& view);
// The queued main-thread geometry block may outlive its producer thread.
void RunMetalView(std::shared_ptr<MetalViewState> view) {
  @autoreleasepool {
    auto state = view->owner;
    const auto loaded = rhwp::metal::LoadMetalApi<NativeApi>(state->path);
    const auto& api = loaded.api;
    id<MTLDevice> device = MTLCreateSystemDefaultDevice();
    id<MTLCommandQueue> queue = [device newCommandQueue];
    uint64_t presenter = 0;
    if (MetalBackendReady(state, loaded, device, queue))
      presenter = CreateMetalPresenter(state, api, device, queue);
    {
      std::lock_guard<std::mutex> lock(state->mutex);
      state->api = api;
      state->ready = presenter && !state->closed;
      view->device = device;
    }
    dispatch_async(dispatch_get_main_queue(), ^{UpdateMetalViewGeometry(view);});
    while (presenter) {
      std::shared_ptr<Job> job;
      std::optional<rhwp::cache::TrimReceipt> trim;
      CAMetalLayer* layer = nil;
      {
        std::unique_lock<std::mutex> lock(state->mutex);
        state->changed.wait(lock, [&] {return state->closed || state->cacheTrim.queued() || (state->pending && view->layerReady);});
        if (state->closed) break;
        trim=state->cacheTrim.take();
        if(!trim) {job = std::move(state->pending);layer = view->layer;state->inFlight = true;}
      }
      if(trim) { @autoreleasepool {RunCacheTrim(state,api,presenter,*trim);} continue; }
      @autoreleasepool {
        id<CAMetalDrawable> drawable = nil;
        bool nativeSubmitted = false;
        try {
        drawable = [layer nextDrawable];
        if (!drawable) {
          {std::lock_guard<std::mutex> lock(state->mutex); if (view->drawableTimeouts != UINT64_MAX) ++view->drawableTimeouts;}
          RetryMetalViewJob(view, job);
          continue;
        }
        id<MTLTexture> target = drawable.texture;
        if (!rhwp::metal::DrawableSize{static_cast<uint32_t>(job->width), static_cast<uint32_t>(job->height)}.matches(target.width, target.height)) {
          {std::lock_guard<std::mutex> lock(state->mutex); if (view->sizeMismatches != UINT64_MAX) ++view->sizeMismatches;}
          RetryMetalViewJob(view, job);
          continue;
        }
        const bool validTarget = target && target.device == device && !target.framebufferOnly &&
          target.textureType == MTLTextureType2D && target.pixelFormat == MTLPixelFormatBGRA8Unorm &&
          target.sampleCount == 1 && (target.usage & (MTLTextureUsageRenderTarget | MTLTextureUsageShaderRead)) ==
              (MTLTextureUsageRenderTarget | MTLTextureUsageShaderRead);
        if (!validTarget) {
          state->fail(@"CAMetalLayer drawable does not match the typed Native Metal target contract.");
          state->close();
          {std::lock_guard<std::mutex> lock(state->mutex);state->inFlight = false;}
          break;
        }
        {
          std::lock_guard<std::mutex> lock(state->mutex);
          if (state->closed || !state->gate.current(job->sequence, job->stamp) || !view->flow.acquire(job->sequence)) {
            state->inFlight = false;
            continue;
          }
        }
        if (!MetalJobCurrent(api, job)) {
          std::lock_guard<std::mutex> lock(state->mutex);
          view->flow.discard_unsubmitted(job->sequence);
          state->inFlight = false;
          if (state->staleDrops != UINT64_MAX) ++state->staleDrops;
          continue;
        }
        nativeSubmitted = true;
        NSDictionary* rendered = api->read(api->render(presenter, (__bridge const void*)target,
            reinterpret_cast<const uint8_t*>(job->request.data()), job->request.size()));
        const bool stale = [rendered[@"code"] isEqual:@"staleFrame"] &&
          [rendered[@"unpublishedTargetSafeToDiscard"] boolValue];
        if (stale) {
          std::lock_guard<std::mutex> lock(state->mutex);
          view->flow.discard_unsubmitted(job->sequence);
          state->inFlight = false;
          if (state->staleDrops != UINT64_MAX) ++state->staleDrops;
          continue;
        }
        if (!MetalProducerComplete(rendered, *job, state->generation)) {
          QuarantineMetalView(view, job, drawable, queue, layer, @"Native Metal completion was not proved; drawable/producer quarantined.");
        }
        const auto measured = CaptureMetalCacheMetrics(api, presenter);
        {
          std::lock_guard<std::mutex> lock(state->mutex);
          view->flow.producer_complete(job->sequence);
        }
        const bool sourceCurrent = MetalJobCurrent(api, job);
        id<MTLCommandBuffer> presentation = [queue commandBuffer];
        if (!presentation) {
          QuarantineMetalView(view, job, drawable, queue, layer, @"Could not create the same-queue Core Animation presentation command.");
        }
        {
          std::lock_guard<std::mutex> lock(state->mutex);
          if (state->closed || !sourceCurrent || !state->gate.current(job->sequence, job->stamp)) {
            view->flow.discard_completed(job->sequence);
            state->inFlight = false;
            if (!sourceCurrent && state->staleDrops != UINT64_MAX) ++state->staleDrops;
            continue;
          }
          // Native's producer completion preceded this same queue. Core Animation
          // owns display/reuse; no FlutterTexture consumer-retire inference exists.
          [presentation presentDrawable:drawable];
          [presentation commit];
        }
        [presentation waitUntilCompleted];
        if (presentation.status != MTLCommandBufferStatusCompleted) {
          QuarantineMetalView(view, job, drawable, queue, layer, @"Core Animation presentation command did not complete; owner quarantined.");
        }
        std::shared_ptr<Job> oldDisplayed;
        bool published = false;
        {
          std::lock_guard<std::mutex> lock(state->mutex);
          if (!state->closed && state->gate.current(job->sequence, job->stamp)) {
            view->flow.handoff(job->sequence);
            oldDisplayed = std::move(view->displayed);
            view->displayed = job;
            view->renderedSequence = job->sequence;
            view->renderedStamp = job->stamp;
            view->cacheMetrics = measured;
            published = true;
            state->error.clear();
            state->errorCode.clear();
          } else {
            view->flow.discard_completed(job->sequence);
          }
          state->inFlight = false;
        }
        if (published && state->producerReady) state->producerReady(job->sequence, job->stamp);
        } catch (const std::exception&) {
          if (nativeSubmitted) QuarantineMetalView(view, job, drawable, queue, layer,
              @"Native Metal view allocation/decoding failed after submission; owner quarantined.");
          state->fail(@"Native Metal view allocation failed before submission.");
          state->close();
          {std::lock_guard<std::mutex> lock(state->mutex);
            view->flow.discard_unsubmitted(job->sequence);state->inFlight=false;}
          break;
        }
        // The autorelease pool releases our drawable reference promptly. Only
        // CAMetalLayer may supply a drawable again after display ownership ends.
      }
    }
    if (presenter) {
      static const uint8_t release[] = "{\"op\":\"release\"}";
      NSDictionary* released = api->read(api->request(presenter, release, sizeof(release)-1));
      if (![released[@"ok"] boolValue]) {
        state->fail(@"Native Metal presenter release was not confirmed.");
        state->close();
        std::unique_lock<std::mutex> lock(state->mutex);
        state->changed.wait(lock, [] {return false;});
      }
    }
    {
      std::lock_guard<std::mutex> lock(state->mutex);
      state->ready = false;
      state->inFlight = false;
      view->flow.close();
      state->finished = view->flow.finish_owner();
      // A bound CAMetalLayer also retains this slot until its own lifetime ends.
      state->slot.reset();
      view->device = nil;
    }
  }
}
}  // namespace

@interface RhwpOwnedMetalLayer : CAMetalLayer
- (instancetype)initWithOwnerSlot:(std::shared_ptr<int>)slot;
@end
@implementation RhwpOwnedMetalLayer {
  std::shared_ptr<int> _ownerSlot;
}
- (id<CAAction>)actionForKey:(NSString*)event {
  (void)event;
  // Override the complete lookup, rather than a delegate fallback. Returning
  // nil here is the final no-action result; NSNull is only a lookup sentinel
  // for delegates/dictionaries and is not itself a CAAction implementation.
  return nil;
}
- (instancetype)initWithOwnerSlot:(std::shared_ptr<int>)slot {
  if ((self = [super init])) _ownerSlot = std::move(slot);
  return self;
}
- (instancetype)initWithLayer:(id)layer {
  if ((self = [super initWithLayer:layer])) {
    if ([layer isKindOfClass:[RhwpOwnedMetalLayer class]])
      _ownerSlot = ((RhwpOwnedMetalLayer*)layer)->_ownerSlot;
  }
  return self;
}
@end

@interface RhwpNativeMetalView : RhwpPlatformView
#if TARGET_OS_IOS
    <FlutterPlatformView>
#endif
- (instancetype)initWithState:(std::shared_ptr<MetalViewState>)state;
- (void)updateMetalGeometry;
- (void)detachMetalLayer;
@end
@implementation RhwpNativeMetalView {
  std::shared_ptr<MetalViewState> _metalState;
}
- (instancetype)initWithState:(std::shared_ptr<MetalViewState>)state {
  if ((self = [super initWithFrame:CGRectZero])) {
    _metalState = std::move(state);
    ScopedMetalViewAnimations immediate;
#if TARGET_OS_IOS
    self.userInteractionEnabled = NO;
    self.isAccessibilityElement = NO;
    self.accessibilityElementsHidden = YES;
#else
    self.wantsLayer = YES;
#endif
    self.hidden = YES;
    auto owner = _metalState->owner;
    std::shared_ptr<int> slot;
    {std::lock_guard<std::mutex> lock(owner->mutex);slot=owner->slot;}
    RhwpOwnedMetalLayer* layer = [[RhwpOwnedMetalLayer alloc] initWithOwnerSlot:std::move(slot)];
    layer.pixelFormat = MTLPixelFormatBGRA8Unorm;
    layer.framebufferOnly = NO;
    layer.maximumDrawableCount = 3;
    layer.allowsNextDrawableTimeout = YES;
    layer.presentsWithTransaction = NO;
    layer.opacity = 1;
    layer.opaque = YES;
#if !TARGET_OS_IOS
    layer.wantsExtendedDynamicRangeContent = NO;
#endif
    CGColorSpaceRef color = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
    layer.colorspace = color;
    if (color) CGColorSpaceRelease(color);
#if TARGET_OS_IOS
    [self.layer addSublayer:layer];
#else
    self.layer = layer;
#endif
    {std::lock_guard<std::mutex> lock(owner->mutex);_metalState->layer = layer;_metalState->view = self;}
  }
  return self;
}
#if TARGET_OS_IOS
- (UIView*)view { return self; }
- (void)layoutSubviews { [super layoutSubviews]; [self updateMetalGeometry]; }
- (void)didMoveToWindow { [super didMoveToWindow]; [self updateMetalGeometry]; }
- (void)traitCollectionDidChange:(UITraitCollection*)previous {
  [super traitCollectionDidChange:previous];
  [self updateMetalGeometry];
}
#else
- (BOOL)isFlipped { return YES; }
- (NSView*)hitTest:(NSPoint)point { (void)point; return nil; }
- (BOOL)acceptsFirstResponder { return NO; }
- (void)setFrameSize:(NSSize)size {
  ScopedMetalViewAnimations immediate;
  [super setFrameSize:size];
  [self updateMetalGeometry];
}
- (void)viewDidMoveToWindow { [super viewDidMoveToWindow]; [self updateMetalGeometry]; }
- (void)viewDidChangeBackingProperties { [super viewDidChangeBackingProperties]; [self updateMetalGeometry]; }
#endif
- (void)setHidden:(BOOL)hidden { ScopedMetalViewAnimations immediate; [super setHidden:hidden]; }
- (void)updateMetalGeometry {
  if (!_metalState) return;
  ScopedMetalViewAnimations immediate;
  auto owner = _metalState->owner;
  CAMetalLayer* layer = nil;
  id<MTLDevice> device = nil;
  {std::lock_guard<std::mutex> lock(owner->mutex);if(owner->closed)return;layer=_metalState->layer;device=_metalState->device;}
#if TARGET_OS_IOS
  const double deviceScale = self.window ? self.traitCollection.displayScale : 0;
  const auto checkedSize = rhwp::metal::DrawableSize::FromBacking(
      std::ceil(self.bounds.size.width * deviceScale), std::ceil(self.bounds.size.height * deviceScale));
  layer.frame = self.bounds;
#else
  const NSRect backing = [self convertRectToBacking:self.bounds];
  const auto checkedSize = rhwp::metal::DrawableSize::FromBacking(backing.size.width, backing.size.height);
  const double deviceScale = self.window ? self.window.backingScaleFactor : 0;
#endif
  const bool geometry = self.window && checkedSize.has_value() &&
      std::isfinite(deviceScale) && deviceScale > 0 && deviceScale <= 16;
  const auto width = geometry ? checkedSize->width : 0;
  const auto height = geometry ? checkedSize->height : 0;
  bool changed;
  {std::lock_guard<std::mutex> lock(owner->mutex);
    changed = _metalState->drawableWidth != width || _metalState->drawableHeight != height ||
        _metalState->drawableDeviceScale != (geometry ? deviceScale : 0);}
  if (changed) CoverMetalViews(_metalState);
  if (layer && device && geometry) {
    layer.device = device;
    layer.contentsScale = deviceScale;
    layer.drawableSize = CGSizeMake(width, height);
  }
  {std::lock_guard<std::mutex> lock(owner->mutex);
    _metalState->layerReady = !owner->closed && layer && device && geometry;
    _metalState->drawableWidth = geometry ? static_cast<uint32_t>(width) : 0;
    _metalState->drawableHeight = geometry ? static_cast<uint32_t>(height) : 0;
    _metalState->drawableDeviceScale = geometry ? deviceScale : 0;}
  owner->changed.notify_one();
}
- (void)detachMetalLayer {
  ScopedMetalViewAnimations immediate;
  self.hidden = YES;
#if TARGET_OS_IOS
  for (CALayer* child in [self.layer.sublayers copy]) {
    if ([child isKindOfClass:RhwpOwnedMetalLayer.class]) [child removeFromSuperlayer];
  }
#else
  self.layer = nil;
  self.wantsLayer = NO;
#endif
}
- (void)dealloc { if (_metalState) StopMetalView(_metalState); }
@end

namespace {
void CoverMetalViews(const std::shared_ptr<MetalViewState>& view) {
  RhwpPlatformView* first = nil;
  RhwpPlatformView* second = nil;
  auto peer = view->tilePeer.lock();
  if (peer) {
    std::scoped_lock lock(view->owner->mutex, peer->owner->mutex);
    view->visibility.invalidate();
    peer->visibility.invalidate();
    first = view->view;
    second = peer->view;
  } else {
    std::lock_guard<std::mutex> lock(view->owner->mutex);
    view->visibility.invalidate();
    first = view->view;
  }
  ScopedMetalViewAnimations immediate;
  first.hidden = YES;
  second.hidden = YES;
}
void UpdateMetalViewGeometry(const std::shared_ptr<MetalViewState>& view) {
  RhwpPlatformView* nativeView = nil;
  {std::lock_guard<std::mutex> lock(view->owner->mutex);nativeView=view->view;}
  if ([nativeView isKindOfClass:[RhwpNativeMetalView class]]) [(RhwpNativeMetalView*)nativeView updateMetalGeometry];
}
// Caller holds the owner lock; group callers hold both owners and supply the
// same complete-batch readiness decision to both member receipts.
NSDictionary* MetalViewStatusLocked(const std::shared_ptr<MetalViewState>& view,
                                    bool registered, bool hasFrame) {
  auto owner=view->owner;
  NSMutableArray* ids=[NSMutableArray arrayWithCapacity:owner->acceptedSnapshots.size()];
  for(const auto id:owner->acceptedSnapshots)[ids addObject:@(id)];
  NSString* error=[[NSString alloc] initWithBytes:owner->error.data() length:owner->error.size() encoding:NSUTF8StringEncoding];
  NSString* code=owner->error.empty()?@"":[[NSString alloc] initWithBytes:owner->errorCode.data() length:owner->errorCode.size() encoding:NSUTF8StringEncoding];
  return @{@"ready":@(owner->ready&&view->layerReady),@"apiReady":@(owner->ready),@"closed":@(owner->closed),@"ownerFinished":@(owner->finished),
    @"registered":@(registered),@"pending":@(owner->pending!=nullptr),@"inFlight":@(owner->inFlight),
    @"hasFrame":@(hasFrame),@"renderedStamp":hasFrame?StampValue(view->renderedStamp):@{},
    @"producerDiagnostics":hasFrame ? (MetalCacheMetricsValue(view->cacheMetrics, view->renderedStamp) ?: (id)[NSNull null]) : (id)[NSNull null],
    @"acceptedStamp":StampValue(owner->acceptedStamp),@"acceptedSnapshots":ids,@"deviceGeneration":@(owner->generation),
    @"closeAcknowledgementRequired":@YES,
    @"presentationKind":@"nativeView",@"viewBound":@(view->bound),@"layerReady":@(view->layerReady),
    @"nativeViewLayerDetached":@(view->layerDetached),@"covered":@(view->visibility.covered()),
    @"visibilitySerial":@(view->visibility.serial()),
    @"drawableWidth":@(view->drawableWidth),@"drawableHeight":@(view->drawableHeight),
    @"drawableDeviceScale":@(view->drawableDeviceScale),
#if TARGET_OS_IOS
    @"backend":@"metalGanesh", @"metalDevice":view->device.name ?: @"",
    @"simulator":@(TARGET_OS_SIMULATOR != 0),
#endif
    @"frames":@(view->flow.scheduled()),@"discardedFrames":@(view->flow.discarded()),
    @"quarantined":@(view->flow.quarantined()),@"drawableTimeouts":@(view->drawableTimeouts),
    @"sizeMismatches":@(view->sizeMismatches),@"staleFramesDropped":@(owner->staleDrops),
    @"wholeFrameReadbacks":@0,@"error":error?:@"",@"errorCode":code?:@"",@"limits":MetalViewLimits()};
}
bool MetalViewCurrentLocked(const std::shared_ptr<MetalViewState>& view) {
  auto owner = view->owner;
  auto displayed = view->displayed;
  return displayed && owner->api && !owner->closed && view->layerReady &&
      view->drawableWidth == static_cast<uint32_t>(displayed->width) &&
      view->drawableHeight == static_cast<uint32_t>(displayed->height) &&
      view->drawableDeviceScale == displayed->stamp.device_scale &&
      owner->gate.current(displayed->sequence, displayed->stamp) &&
      view->renderedStamp == displayed->stamp && MetalJobCurrent(owner->api, displayed);
}
NSDictionary* MetalViewStatus(const std::shared_ptr<MetalViewState>& view, bool registered) {
  std::unique_lock<std::mutex> lock(view->owner->mutex);
  const bool hasFrame = MetalViewCurrentLocked(view);
  if (!hasFrame) view->visibility.invalidate();
  NSDictionary* status = MetalViewStatusLocked(view, registered, hasFrame);
  RhwpPlatformView* staleView = hasFrame ? nil : view->view;
  lock.unlock();
  staleView.hidden = YES;
  return status;
}
NSDictionary* MetalRetireAck(uint64_t handle) {
  return @{@"textureId":@(handle),@"acknowledged":@YES,@"closed":@YES,@"ownerFinished":@YES,
    @"registered":@NO,@"nativeViewLayerDetached":@YES};
}
void StopMetalView(std::shared_ptr<MetalViewState> view) {
  auto owner = view->owner;
  owner->close();
  auto detach = ^{
    CoverMetalViews(view);
    std::shared_ptr<Job> oldDisplayed;
    RhwpPlatformView* nativeView = nil;
    {std::lock_guard<std::mutex> lock(owner->mutex);
      view->flow.close();view->visibility.close();view->layerReady=false;view->layerDetached=true;
      nativeView=view->view;view->view=nil;view->layer=nil;oldDisplayed=std::move(view->displayed);}
    if ([nativeView isKindOfClass:[RhwpNativeMetalView class]]) [(RhwpNativeMetalView*)nativeView detachMetalLayer];
  };
  if ([NSThread isMainThread]) detach(); else dispatch_async(dispatch_get_main_queue(), detach);
  owner->changed.notify_one();
}
}  // namespace

@interface RhwpMetalViewPlugin : NSObject <FlutterPlugin, FlutterPlatformViewFactory>
- (void)handleCall:(FlutterMethodCall*)call result:(FlutterResult)result;
- (void)handleTileGroupCall:(FlutterMethodCall*)call result:(FlutterResult)result;
@end
@implementation RhwpMetalViewPlugin {
  RhwpProducerReadyEvents* _readyEvents;
  rhwp::metal::RetirementRegistry<MetalViewState,MetalViewReceipt> _views;
  rhwp::tiles::Identity _tileGroup;
  __strong NSDictionary* _tileTerminal;
  std::array<uint64_t, 2> _unexposedCreations;
}
+ (void)registerWithRegistrar:(id<FlutterPluginRegistrar>)registrar {
  RhwpMetalViewPlugin* plugin = [[RhwpMetalViewPlugin alloc] init];
  plugin->_readyEvents = [[RhwpProducerReadyEvents alloc] initWithMessenger:registrar.messenger
      name:[kMetalChannel stringByAppendingString:@"/events"]];
  FlutterMethodChannel* channel = [FlutterMethodChannel methodChannelWithName:kMetalChannel
      binaryMessenger:registrar.messenger];
  [registrar addMethodCallDelegate:plugin channel:channel];
  [registrar registerViewFactory:plugin withId:@"rhwp_native/metal_view"];
}
- (NSObject<FlutterMessageCodec>*)createArgsCodec { return [FlutterStandardMessageCodec sharedInstance]; }
- (RhwpNativeMetalView*)bindView:(int64_t)viewId arguments:(id)args {
  uint64_t handle = 0;
  if (![NSThread isMainThread] || viewId < 0 || ![args isKindOfClass:[NSDictionary class]] ||
      !Unsigned(args[@"handle"], handle) || !handle || !_views.registered(handle)) return nil;
  auto state = _views.lookup(handle);
  {std::lock_guard<std::mutex> lock(state->owner->mutex);
    if (state->bound || state->owner->closed) return nil;
    state->bound=true;state->viewIdentifier=static_cast<uint64_t>(viewId);}
  return [[RhwpNativeMetalView alloc] initWithState:state];
}
#if TARGET_OS_IOS
- (NSObject<FlutterPlatformView>*)createWithFrame:(CGRect)frame viewIdentifier:(int64_t)viewId arguments:(id)args {
  RhwpNativeMetalView* view = [self bindView:viewId arguments:args] ?: [[RhwpNativeMetalView alloc] initWithFrame:frame];
  view.userInteractionEnabled = NO;
  view.frame = frame;
  return view;
}
#else
- (NSView*)createWithViewIdentifier:(int64_t)viewId arguments:(id)args {
  return [self bindView:viewId arguments:args] ?: [[NSView alloc] initWithFrame:NSZeroRect];
}
#endif
- (void)handleMethodCall:(FlutterMethodCall*)call result:(FlutterResult)result {
  try { [self handleCall:call result:result]; }
  catch (const std::invalid_argument& error) {result([FlutterError errorWithCode:@"arguments" message:[NSString stringWithUTF8String:error.what()] details:nil]);}
  catch (const std::exception&) {result([FlutterError errorWithCode:@"nativeAllocation" message:@"Native Metal view allocation failed." details:nil]);}
}
- (void)handleCall:(FlutterMethodCall*)call result:(FlutterResult)result {
  if (![NSThread isMainThread]) {result([FlutterError errorWithCode:@"platformThread" message:@"Metal view calls require the platform thread." details:nil]);return;}
  if ([call.method isEqualToString:@"capabilities"]) {result(MetalViewLimits());return;}
  if (![call.arguments isKindOfClass:[NSDictionary class]]) {result([FlutterError errorWithCode:@"arguments" message:@"Expected an argument map." details:nil]);return;}
  NSDictionary* arguments = call.arguments;
  if ([call.method isEqualToString:@"createGroup"] || [call.method isEqualToString:@"submitGroup"] ||
      [call.method isEqualToString:@"statusGroup"] || [call.method isEqualToString:@"closeGroup"] ||
      [call.method isEqualToString:@"retireGroupAck"] || [call.method isEqualToString:@"setCoveredGroup"] ||
      (([call.method isEqualToString:@"trimCache"] || [call.method isEqualToString:@"trimCacheStatus"]) && arguments[@"groupId"])) {
    [self handleTileGroupCall:call result:result];return;
  }
  if ([call.method isEqualToString:@"create"]) {
    NSString* input=arguments[@"libraryPath"];
    NSString* path = MetalModulePath(input);
    if (!path) {result([FlutterError errorWithCode:@"arguments" message:@"Invalid Native module identity." details:nil]);return;}
    if(_views.size()>=2){result([FlutterError errorWithCode:@"backpressure" message:@"Two native views or unacknowledged close records are retained." details:nil]);return;}
    auto slot=std::shared_ptr<int>(new int(0),[](int* value){if(*value)--activeProducers;delete value;});
    int active=activeProducers.load();
    while(active<2&&!activeProducers.compare_exchange_weak(active,active+1)){}
    if(active>=2){result([FlutterError errorWithCode:@"backpressure" message:@"Two native producers/layers are retained." details:nil]);return;}
    *slot=1;
    uint64_t generation=nextDeviceGeneration.load();
    while(generation<=INT64_MAX&&!nextDeviceGeneration.compare_exchange_weak(generation,generation+1)){}
    uint64_t handle=nextMetalViewHandle.load();
    while(handle<=INT64_MAX&&!nextMetalViewHandle.compare_exchange_weak(handle,handle+1)){}
    if(!generation||generation>INT64_MAX||!handle||handle>INT64_MAX||!path.UTF8String){result([FlutterError errorWithCode:@"generation" message:@"Native view identity is exhausted or path invalid." details:nil]);return;}
    auto owner=std::make_shared<State>(generation,path.UTF8String,std::move(slot));
    owner->producerReady = ProducerReadyCallback(_readyEvents, handle);
    auto view=std::make_shared<MetalViewState>(owner);
    if(!_views.insert(handle,view)){result([FlutterError errorWithCode:@"backpressure" message:@"Native view registry capacity is exhausted." details:nil]);return;}
    try {std::thread([view] {
      try {RunMetalView(view);}
      catch (const std::exception&) {view->owner->fail(@"Native Metal view owner stopped unexpectedly; completion remains unconfirmed.");view->owner->close();}
    }).detach();}
    catch(const std::exception&){_views.erase_unstarted(handle);owner->close();throw;}
    result(@{@"textureId":@(handle),@"deviceGeneration":@(generation),@"initializing":@YES,@"ready":@NO,
      @"producerReadyEvents":@YES,
      @"presentationKind":@"nativeView",@"viewType":@"rhwp_native/metal_view",@"limits":MetalViewLimits()});return;
  }
  uint64_t handle = 0;
  if(!Unsigned(arguments[@"textureId"],handle)||!handle){result([FlutterError errorWithCode:@"arguments" message:@"Invalid native view handle." details:nil]);return;}
  if (_tileGroup.valid() && (handle == _tileGroup.textures[0] || handle == _tileGroup.textures[1])) {
    result([FlutterError errorWithCode:@"contextChanged" message:@"Tile members must be submitted, covered and retired through their group." details:nil]);return;
  }
  auto view=_views.lookup(handle);
  if(!view){
    const auto* receipt=_views.receipt(handle);
    if(receipt&&([call.method isEqualToString:@"status"]||[call.method isEqualToString:@"close"])){
      result(receipt->status);return;
    }
    if(receipt&&[call.method isEqualToString:@"retireAck"]){result(MetalRetireAck(handle));return;}
    result([FlutterError errorWithCode:@"closed" message:@"Unknown native view or expired acknowledged close receipt." details:nil]);return;
  }
  auto owner=view->owner;
  if([call.method isEqualToString:@"trimCache"] || [call.method isEqualToString:@"trimCacheStatus"]) {
    result(CacheTrimCall(owner,handle,arguments,[call.method isEqualToString:@"trimCacheStatus"]));return;
  }
  if([call.method isEqualToString:@"status"]){result(MetalViewStatus(view,_views.registered(handle)));return;}
  if([call.method isEqualToString:@"retireAck"]){
    bool complete;
    {std::lock_guard<std::mutex> lock(owner->mutex);
      complete=owner->closed&&owner->finished&&!owner->inFlight&&view->layerDetached&&!view->flow.quarantined();}
    if(_views.registered(handle)||!complete){
      result([FlutterError errorWithCode:@"retirePending" message:@"Producer completion and layer detach must be observed before close acknowledgment." details:nil]);return;
    }
    NSDictionary* status=MetalViewStatus(view,false);
    if(!_views.acknowledge(handle,complete,MetalViewReceipt{status})){
      result([FlutterError errorWithCode:@"retirePending" message:@"Native view close acknowledgment is not ready." details:nil]);return;
    }
    result(MetalRetireAck(handle));return;
  }
  if([call.method isEqualToString:@"submit"]){
    uint64_t clear = 0;
    if(!Unsigned(arguments[@"clearColor"],clear,UINT32_MAX)||(clear>>24)!=0xff){
      result([FlutterError errorWithCode:@"arguments" message:@"Metal presentation requires an opaque ARGB clear color." details:nil]);return;
    }
    auto job=ParseJob(arguments,owner->generation,false);
    if(!job){result([FlutterError errorWithCode:@"arguments" message:@"Invalid full stamp, placements, or bounded geometry." details:nil]);return;}
    const bool accepted=_views.registered(handle)&&owner->enqueue(job);
    if(accepted){
      RhwpPlatformView* nativeView=nil;
      {std::lock_guard<std::mutex> lock(owner->mutex);view->visibility.invalidate();nativeView=view->view;}
      nativeView.hidden=YES;
    }
    result(@{@"accepted":@(accepted),@"acceptedStamp":accepted?StampValue(job->stamp):@{},
      @"reason":accepted?@"accepted":@"notReadyOrStale",@"limits":MetalViewLimits()});return;
  }
  if([call.method isEqualToString:@"close"]){
    _views.close(handle);
    StopMetalView(view);
    bool finished;{std::lock_guard<std::mutex> lock(owner->mutex);finished=owner->finished;}
    result(@{@"closed":@YES,@"ownerCompletionPending":@(!finished),@"limits":MetalViewLimits()});return;
  }
  if([call.method isEqualToString:@"setCovered"]){
    std::unique_lock<std::mutex> lock(owner->mutex);
    const auto displayed=view->displayed;
    const bool hasFrame=MetalViewCurrentLocked(view);
    if(!hasFrame)view->visibility.invalidate();
    id covered=arguments[@"covered"];
    if(![covered isKindOfClass:[NSNumber class]]||CFGetTypeID((__bridge CFTypeRef)covered)!=CFBooleanGetTypeID()){
      result([FlutterError errorWithCode:@"arguments" message:@"covered must be a boolean." details:nil]);return;}
    uint64_t serial = 0;
    if(!Unsigned(arguments[@"visibilitySerial"],serial)||!serial){
      result([FlutterError errorWithCode:@"arguments" message:@"visibilitySerial must be a positive integer." details:nil]);return;}
    const bool wantCover=[covered boolValue];
    const bool stampMatches=hasFrame&&[arguments[@"stamp"] isKindOfClass:[NSDictionary class]]&&
      [arguments[@"stamp"] isEqual:StampValue(displayed->stamp)];
    const bool accepted=view->visibility.apply(serial,wantCover,stampMatches);
    RhwpPlatformView* nativeView=view->view;
    const bool hide=view->visibility.covered();
    const auto appliedSerial=view->visibility.serial();
    NSDictionary* renderedStamp=hasFrame?StampValue(view->renderedStamp):@{};
    lock.unlock();
    if(accepted||appliedSerial==serial)nativeView.hidden=hide;
    result(@{@"textureId":@(handle),@"covered":@(hide),@"visibilitySerial":@(appliedSerial),
      @"accepted":@(accepted),@"renderedStamp":renderedStamp});return;
  }
  result(FlutterMethodNotImplemented);
}
#include "MetalTileGroupMethods.inc"
- (void)dealloc {[_readyEvents shutdown];for(const auto& item:_views.records())StopMetalView(item.second.value);}
@end
