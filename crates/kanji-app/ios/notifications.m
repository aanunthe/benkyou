#import <Foundation/Foundation.h>
#import <UserNotifications/UserNotifications.h>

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
