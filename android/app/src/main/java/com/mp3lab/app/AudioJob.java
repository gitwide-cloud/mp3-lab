package com.mp3lab.app;
import com.arthenica.ffmpegkit.*;
import java.io.IOException;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;

/** Wait off the UI thread while keeping the exact FFmpeg session cancellable. */
final class AudioJob {
    static void run(String[] args,AtomicBoolean cancel)throws Exception{
        if(cancel.get())throw new IOException("Cancelled");CountDownLatch done=new CountDownLatch(1);
        FFmpegSession session=FFmpegKit.executeWithArgumentsAsync(args,result->done.countDown());
        while(!done.await(100,TimeUnit.MILLISECONDS)){if(cancel.get())FFmpegKit.cancel(session.getSessionId());}
        if(cancel.get()||!ReturnCode.isSuccess(session.getReturnCode()))throw new IOException(cancel.get()?"Cancelled":"Audio processing failed");
    }
}
