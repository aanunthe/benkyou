#import <Foundation/Foundation.h>
#import <UIKit/UIKit.h>
#import <UserNotifications/UserNotifications.h>
#include <stdlib.h>
#include <string.h>

static NSString *gPendingUpdateResult = nil;
static NSString *const kAllowedUpdateApiUrl =
    @"https://api.github.com/repos/aanunthe/benkyou/releases/latest";
static NSString *const kAllowedReleasePrefix =
    @"https://github.com/aanunthe/benkyou/";
static NSString *const kUpdateErrorSentinel = @"__ERROR__";
static const NSUInteger kMaxUpdateBytes = 512 * 1024;

void benkyou_ios_sync_reminders(const char *json_utf8) {
    @autoreleasepool {
        if (json_utf8 == NULL) {
            return;
        }
        NSString *jsonStr = [NSString stringWithUTF8String:json_utf8];
        if (jsonStr == nil) {
            return;
        }
        NSData *data = [jsonStr dataUsingEncoding:NSUTF8StringEncoding];
        if (data == nil) {
            return;
        }
        NSError *parseErr = nil;
        id rootObj = [NSJSONSerialization JSONObjectWithData:data options:0 error:&parseErr];
        if (parseErr != nil || ![rootObj isKindOfClass:[NSDictionary class]]) {
            return;
        }
        NSDictionary *root = (NSDictionary *)rootObj;
        BOOL enabled = [root[@"enabled"] boolValue];
        NSArray *slots = [root[@"slots"] isKindOfClass:[NSArray class]] ? root[@"slots"] : @[];

        UNUserNotificationCenter *center = [UNUserNotificationCenter currentNotificationCenter];
        [center removeAllPendingNotificationRequests];

        if (!enabled || [slots count] == 0) {
            return;
        }

        [center requestAuthorizationWithOptions:(UNAuthorizationOptionAlert | UNAuthorizationOptionSound)
                              completionHandler:^(BOOL granted, NSError * _Nullable error) {
            if (!granted || error != nil) {
                return;
            }
            for (id slotObj in slots) {
                if (![slotObj isKindOfClass:[NSDictionary class]]) {
                    continue;
                }
                NSDictionary *slot = (NSDictionary *)slotObj;
                NSInteger slotId = [slot[@"id"] integerValue];
                NSInteger hour = [slot[@"hour"] integerValue];
                NSInteger minute = [slot[@"minute"] integerValue];
                NSInteger mask = [slot[@"weekdays_mask"] integerValue] & 0x7F;
                if (hour < 0 || hour > 23 || minute < 0 || minute > 59 || mask == 0) {
                    continue;
                }
                NSString *title = [slot[@"title"] isKindOfClass:[NSString class]]
                    ? slot[@"title"]
                    : @"Hey! Quick Japanese check-in";
                NSString *body = [slot[@"body"] isKindOfClass:[NSString class]]
                    ? slot[@"body"]
                    : @"Five relaxed minutes keeps your kanji fresh. You've got this!";

                for (NSInteger bit = 0; bit < 7; bit++) {
                    if ((mask & (1 << bit)) == 0) {
                        continue;
                    }
                    // Benkyou bit 0=Mon..6=Sun -> Apple NSDateComponents weekday 1=Sun, 2=Mon..7=Sat
                    NSInteger appleWeekday = (bit == 6) ? 1 : (bit + 2);
                    NSDateComponents *dc = [[NSDateComponents alloc] init];
                    dc.weekday = appleWeekday;
                    dc.hour = hour;
                    dc.minute = minute;

                    UNMutableNotificationContent *content = [[UNMutableNotificationContent alloc] init];
                    content.title = title;
                    content.body = body;
                    content.sound = [UNNotificationSound defaultSound];

                    UNCalendarNotificationTrigger *trigger =
                        [UNCalendarNotificationTrigger triggerWithDateMatchingComponents:dc repeats:YES];
                    NSString *identifier = [NSString stringWithFormat:@"benkyou_rem_%ld_%ld",
                                            (long)slotId, (long)bit];
                    UNNotificationRequest *req =
                        [UNNotificationRequest requestWithIdentifier:identifier content:content trigger:trigger];
                    [center addNotificationRequest:req withCompletionHandler:nil];
                }
            }
        }];
    }
}

int benkyou_ios_export_json(const char *filename_utf8, const char *json_utf8) {
    @autoreleasepool {
        if (filename_utf8 == NULL || json_utf8 == NULL) {
            return 0;
        }
        NSString *rawName = [NSString stringWithUTF8String:filename_utf8];
        NSString *safeName = rawName != nil ? [rawName lastPathComponent] : nil;
        if (safeName == nil || safeName.length == 0) {
            safeName = @"benkyou-backup.json";
        }
        NSString *jsonStr = [NSString stringWithUTF8String:json_utf8];
        if (jsonStr == nil) {
            return 0;
        }
        NSData *data = [jsonStr dataUsingEncoding:NSUTF8StringEncoding];
        if (data == nil) {
            return 0;
        }
        NSString *path = [NSTemporaryDirectory() stringByAppendingPathComponent:safeName];
        NSError *writeErr = nil;
        if (![data writeToFile:path options:NSDataWritingAtomic error:&writeErr]) {
            return 0;
        }
        NSURL *fileURL = [NSURL fileURLWithPath:path];

        dispatch_async(dispatch_get_main_queue(), ^{
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wunguarded-availability-new"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
            UIWindow *keyWindow = nil;
            if ([[UIApplication sharedApplication] respondsToSelector:@selector(connectedScenes)]) {
                for (UIScene *scene in [UIApplication sharedApplication].connectedScenes) {
                    if (![scene isKindOfClass:[UIWindowScene class]]) {
                        continue;
                    }
                    UIWindowScene *ws = (UIWindowScene *)scene;
                    if (ws.activationState != UISceneActivationStateForegroundActive) {
                        continue;
                    }
                    for (UIWindow *win in ws.windows) {
                        if (win.isKeyWindow) {
                            keyWindow = win;
                            break;
                        }
                    }
                    if (keyWindow != nil) {
                        break;
                    }
                }
                if (keyWindow == nil) {
                    for (UIScene *scene in [UIApplication sharedApplication].connectedScenes) {
                        if (![scene isKindOfClass:[UIWindowScene class]]) {
                            continue;
                        }
                        UIWindowScene *ws = (UIWindowScene *)scene;
                        for (UIWindow *win in ws.windows) {
                            if (win.rootViewController != nil) {
                                keyWindow = win;
                                break;
                            }
                        }
                        if (keyWindow != nil) {
                            break;
                        }
                    }
                }
            }
            if (keyWindow == nil) {
                keyWindow = [UIApplication sharedApplication].keyWindow;
            }
            UIViewController *topVC = keyWindow.rootViewController;
            while (topVC != nil && topVC.presentedViewController != nil) {
                topVC = topVC.presentedViewController;
            }
            if (topVC == nil) {
                return;
            }

            UIViewController *presenter = nil;
            if ([UIDocumentPickerViewController instancesRespondToSelector:@selector(initForExportingURLs:asCopy:)]) {
                UIDocumentPickerViewController *picker =
                    [[UIDocumentPickerViewController alloc] initForExportingURLs:@[fileURL] asCopy:YES];
                presenter = picker;
            } else {
                UIActivityViewController *activity =
                    [[UIActivityViewController alloc] initWithActivityItems:@[fileURL] applicationActivities:nil];
                presenter = activity;
            }
            if (presenter.popoverPresentationController != nil) {
                CGRect bounds = topVC.view.bounds;
                presenter.popoverPresentationController.sourceView = topVC.view;
                presenter.popoverPresentationController.sourceRect = CGRectMake(
                    bounds.origin.x + bounds.size.width * 0.5,
                    bounds.origin.y + bounds.size.height * 0.5,
                    1.0,
                    1.0
                );
            }
            [topVC presentViewController:presenter animated:YES completion:nil];
#pragma clang diagnostic pop
        });
        return 1;
    }
}

void benkyou_ios_check_updates(const char *url_utf8) {
    @autoreleasepool {
        if (url_utf8 == NULL) {
            return;
        }
        NSString *urlStr = [NSString stringWithUTF8String:url_utf8];
        if (urlStr == nil || ![urlStr isEqualToString:kAllowedUpdateApiUrl]) {
            return;
        }
        NSURL *url = [NSURL URLWithString:urlStr];
        if (url == nil) {
            return;
        }

        @synchronized([NSProcessInfo processInfo]) {
            gPendingUpdateResult = nil;
        }

        NSURLSessionConfiguration *config = [NSURLSessionConfiguration ephemeralSessionConfiguration];
        config.timeoutIntervalForRequest = 6.0;
        config.timeoutIntervalForResource = 6.0;
        config.requestCachePolicy = NSURLRequestReloadIgnoringLocalCacheData;
        NSURLSession *session = [NSURLSession sessionWithConfiguration:config];

        NSMutableURLRequest *request = [NSMutableURLRequest requestWithURL:url];
        request.HTTPMethod = @"GET";
        [request setValue:@"application/vnd.github+json" forHTTPHeaderField:@"Accept"];
        [request setValue:@"Benkyou" forHTTPHeaderField:@"User-Agent"];
        [request setValue:@"2022-11-28" forHTTPHeaderField:@"X-GitHub-Api-Version"];

        NSURLSessionDataTask *task =
            [session dataTaskWithRequest:request
                       completionHandler:^(NSData * _Nullable data,
                                           NSURLResponse * _Nullable response,
                                           NSError * _Nullable error) {
            NSString *result = kUpdateErrorSentinel;
            if (error == nil && [response isKindOfClass:[NSHTTPURLResponse class]]) {
                NSHTTPURLResponse *httpResp = (NSHTTPURLResponse *)response;
                if (httpResp.statusCode == 200 && data != nil && data.length <= kMaxUpdateBytes) {
                    NSString *body = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
                    if (body != nil) {
                        result = body;
                    }
                }
            }
            @synchronized([NSProcessInfo processInfo]) {
                gPendingUpdateResult = result;
            }
            [session finishTasksAndInvalidate];
        }];
        [task resume];
    }
}

char *benkyou_ios_consume_update_result(void) {
    @autoreleasepool {
        NSString *captured = nil;
        @synchronized([NSProcessInfo processInfo]) {
            captured = gPendingUpdateResult;
            gPendingUpdateResult = nil;
        }
        if (captured == nil) {
            return NULL;
        }
        const char *utf8 = [captured UTF8String];
        if (utf8 == NULL) {
            return NULL;
        }
        return strdup(utf8);
    }
}

void benkyou_ios_free_string(char *ptr) {
    if (ptr != NULL) {
        free(ptr);
    }
}

int benkyou_ios_open_url(const char *url_utf8) {
    @autoreleasepool {
        if (url_utf8 == NULL) {
            return 0;
        }
        NSString *urlStr = [NSString stringWithUTF8String:url_utf8];
        if (urlStr == nil || ![urlStr hasPrefix:kAllowedReleasePrefix]) {
            return 0;
        }
        NSURL *url = [NSURL URLWithString:urlStr];
        if (url == nil) {
            return 0;
        }
        dispatch_async(dispatch_get_main_queue(), ^{
            [[UIApplication sharedApplication] openURL:url options:@{} completionHandler:nil];
        });
        return 1;
    }
}
