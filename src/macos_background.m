#import <AppKit/AppKit.h>

void *savanna_macos_begin_activity(void) {
    @autoreleasepool {
        NSActivityOptions options = NSActivityUserInitiatedAllowingIdleSystemSleep
            | NSActivityLatencyCritical;
        id<NSObject> token = [[NSProcessInfo processInfo]
            beginActivityWithOptions:options reason:@"Gizlet background gameplay"];
        return (__bridge_retained void *)token;
    }
}

void savanna_macos_end_activity(void *token) {
    @autoreleasepool {
        [[NSProcessInfo processInfo] endActivity:(__bridge_transfer id<NSObject>)token];
    }
}

void savanna_macos_order_window_back(void *handle) {
    @autoreleasepool {
        [(__bridge NSWindow *)handle orderBack:nil];
    }
}
