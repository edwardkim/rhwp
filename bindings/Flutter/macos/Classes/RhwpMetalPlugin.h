#import <TargetConditionals.h>
#if TARGET_OS_IOS
#import <Flutter/Flutter.h>
#else
#import <FlutterMacOS/FlutterMacOS.h>
#endif

/// Explicit WIP: immutable bounded GPU frames, no consumer-retirement signal.
@interface RhwpMetalPlugin : NSObject <FlutterPlugin>
@end
