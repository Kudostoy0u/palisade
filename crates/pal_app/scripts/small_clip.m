// small_clip IN.mp4 OUT.mp4 BYTES: the clip 1280 wide, at the bit rate that keeps it under BYTES, with the video hardware. Built and used by small_clip.sh.
#import <AVFoundation/AVFoundation.h>
int main(int argc, const char **argv) { @autoreleasepool {
    if (argc != 4) return 2;
    NSURL *in = [NSURL fileURLWithPath:@(argv[1])], *out = [NSURL fileURLWithPath:@(argv[2])]; [NSFileManager.defaultManager removeItemAtURL:out error:nil];
    #pragma clang diagnostic push
    #pragma clang diagnostic ignored "-Wdeprecated-declarations"
    AVURLAsset *a = [AVURLAsset assetWithURL:in]; AVAssetTrack *t = [a tracksWithMediaType:AVMediaTypeVideo].firstObject; if (!t) return 1;
    double sec = CMTimeGetSeconds(a.duration); int w = MIN(1280, (int)t.naturalSize.width) & ~1, h = (int)(w * t.naturalSize.height / t.naturalSize.width) & ~1;
    #pragma clang diagnostic pop
    NSError *e = nil; AVAssetReader *r = [AVAssetReader assetReaderWithAsset:a error:&e]; AVAssetWriter *o = [AVAssetWriter assetWriterWithURL:out fileType:AVFileTypeMPEG4 error:&e]; if (!r || !o) return 1;
    AVAssetReaderTrackOutput *ro = [AVAssetReaderTrackOutput assetReaderTrackOutputWithTrack:t outputSettings:@{ (id)kCVPixelBufferPixelFormatTypeKey: @(kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange) }];
    AVAssetWriterInput *wi = [AVAssetWriterInput assetWriterInputWithMediaType:AVMediaTypeVideo outputSettings:@{ AVVideoCodecKey: AVVideoCodecTypeH264, AVVideoWidthKey: @(w), AVVideoHeightKey: @(h),
        AVVideoCompressionPropertiesKey: @{ AVVideoAverageBitRateKey: @((long)(atof(argv[3]) * 8 / sec)), AVVideoProfileLevelKey: AVVideoProfileLevelH264HighAutoLevel } }];
    [r addOutput:ro]; [o addInput:wi]; o.shouldOptimizeForNetworkUse = YES; if (![r startReading] || ![o startWriting]) return 1; [o startSessionAtSourceTime:kCMTimeZero];
    CMSampleBufferRef b; BOOL ok = YES;
    while (ok && (b = [ro copyNextSampleBuffer])) { while (!wi.readyForMoreMediaData && o.status == AVAssetWriterStatusWriting) usleep(2000); ok = [wi appendSampleBuffer:b]; CFRelease(b); }
    [wi markAsFinished]; dispatch_semaphore_t s = dispatch_semaphore_create(0); [o finishWritingWithCompletionHandler:^{ dispatch_semaphore_signal(s); }]; dispatch_semaphore_wait(s, DISPATCH_TIME_FOREVER);
    return ok && r.status == AVAssetReaderStatusCompleted && o.status == AVAssetWriterStatusCompleted ? 0 : 1; } }
