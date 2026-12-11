package com.mp3lab.app;

import ai.onnxruntime.*;
import com.arthenica.ffmpegkit.*;
import java.io.*;
import java.nio.*;
import java.util.*;
import java.util.concurrent.atomic.AtomicBoolean;

/** One CPU inference job, eleven-second windows, no network or AMP Verse dependency. */
final class StemEngine implements AutoCloseable {
    static final String HASH="98228931494151762a1c4ab1ec7899a894b1f81fd4a509921a9d2f9bacc50845";
    static final java.util.concurrent.Semaphore MODEL_SLOT=new java.util.concurrent.Semaphore(1);
    final OrtEnvironment environment=OrtEnvironment.getEnvironment();final OrtSession session;final OrtSession.SessionOptions options;
    StemEngine(android.content.Context context)throws Exception{
        if(!MODEL_SLOT.tryAcquire())throw new IOException("Another stem job is finishing; try again shortly");
        try{
        byte[] model;try(InputStream in=context.getAssets().open("models/scnet.int8.onnx");ByteArrayOutputStream out=new ByteArrayOutputStream()){MainActivity.copy(in,out);model=out.toByteArray();}
        StringBuilder hash=new StringBuilder();for(byte b:java.security.MessageDigest.getInstance("SHA-256").digest(model))hash.append(String.format(Locale.ROOT,"%02x",b&255));if(model.length!=12900277||!HASH.equals(hash.toString()))throw new IOException("Bundled stem model verification failed");
        options=new OrtSession.SessionOptions();try{options.setIntraOpNumThreads(2);options.setInterOpNumThreads(1);options.setCPUArenaAllocator(false);options.setMemoryPatternOptimization(false);options.setOptimizationLevel(OrtSession.SessionOptions.OptLevel.ALL_OPT);options.addConfigEntry("session.intra_op.allow_spinning","0");options.addConfigEntry("session.inter_op.allow_spinning","0");session=environment.createSession(model,options);}catch(Exception error){options.close();throw error;}
        if(!session.getInputNames().equals(Collections.singleton("mix_spec"))||!session.getOutputNames().equals(Collections.singleton("stems_spec"))){session.close();options.close();throw new IOException("Unexpected stem model contract");}
        }catch(Exception|LinkageError error){MODEL_SLOT.release();throw error;}
    }
    float[][] separate(float[] original)throws Exception{return separate(original,new AtomicBoolean());}
    float[][] separate(float[] original,AtomicBoolean cancel)throws Exception{
        if(cancel.get())throw new IOException("Cancelled");Spectral.Input input=Spectral.analyze(original);int frames=original.length/2;
        try(OrtSession.RunOptions options=new OrtSession.RunOptions();OnnxTensor tensor=OnnxTensor.createTensor(environment,FloatBuffer.wrap(input.values),new long[]{1,4,2049,476})){
            AtomicBoolean finished=new AtomicBoolean();Thread watcher=new Thread(()->{try{while(!finished.get()){if(cancel.get()){options.setTerminate(true);break;}Thread.sleep(50);}}catch(Exception ignored){}},"MP3 Lab inference cancel");watcher.start();
            try(OrtSession.Result output=session.run(Collections.singletonMap("mix_spec",tensor),options)){
                OnnxTensor value=(OnnxTensor)output.get("stems_spec").orElseThrow(()->new IOException("No separated spectrum"));if(!Arrays.equals(value.getInfo().getShape(),new long[]{1,16,2049,476}))throw new IOException("Invalid stem output shape");
                FloatBuffer spectrum=value.getFloatBuffer();float[] vocals=Spectral.synthesize(spectrum,3,frames,input.scale),drums=Spectral.synthesize(spectrum,0,frames,input.scale),bass=Spectral.synthesize(spectrum,1,frames,input.scale),other=new float[original.length];for(int i=0;i<other.length;i++)other[i]=original[i]-vocals[i]-drums[i]-bass[i];if(cancel.get())throw new IOException("Cancelled");return new float[][]{vocals,drums,bass,other};
            }finally{finished.set(true);watcher.interrupt();watcher.join();}
        }
    }
    interface Progress{void window(double done,double total);}
    void render(File source,double start,double length,float[] levels,File output,File cache,AtomicBoolean cancel,Progress progress)throws Exception{
        render(source,start,length,levels,output,cache,cancel,progress,"alimiter=limit=0.95:level=0:latency=1");
    }
    void render(File source,double start,double length,float[] levels,File output,File cache,AtomicBoolean cancel,Progress progress,String finishingFilters)throws Exception{
        if(length<=0||length>600||!Double.isFinite(length)||!Double.isFinite(start)||start<0||levels.length!=4)throw new IOException("Stem processing supports selections up to 10 minutes on mobile");for(float value:levels)if(!Float.isFinite(value)||value<0||value>2)throw new IOException("Invalid stem balance");
        File raw=File.createTempFile("stem-mix-",".pcm",cache),window=File.createTempFile("stem-window-",".pcm",cache);int total=(int)Math.round(length*44100),at=0,overlap=22050,hop=Spectral.FRAMES-overlap;float[] tail=new float[0];
        try{
            try(DataOutputStream mixed=new DataOutputStream(new BufferedOutputStream(new FileOutputStream(raw),65536))){while(at<total){if(cancel.get())throw new IOException("Stem processing cancelled");int frames=Math.min(Spectral.FRAMES,total-at);
                AudioJob.run(new String[]{"-y","-v","error","-ss",Double.toString(start+at/44100.),"-i",source.toString(),"-t",Double.toString(frames/44100.),"-vn","-ac","2","-ar","44100","-f","f32le",window.toString()},cancel);
                if(window.length()>Spectral.FRAMES*8L||window.length()%8!=0||window.length()==0)throw new IOException("Invalid decoded stem window");float[] audio=new float[(int)window.length()/4];try(DataInputStream in=new DataInputStream(new BufferedInputStream(new FileInputStream(window)))){for(int i=0;i<audio.length;i++)audio[i]=Float.intBitsToFloat(Integer.reverseBytes(in.readInt()));}
                float[][] parts=separate(audio,cancel);float[] result=new float[audio.length];for(int i=0;i<result.length;i++)for(int p=0;p<4;p++)result[i]+=parts[p][i]*levels[p];int blend=Math.min(tail.length,result.length)/2;for(int f=0;f<blend;f++){float ratio=f/(float)Math.max(1,blend-1);for(int ch=0;ch<2;ch++){int i=f*2+ch;result[i]=tail[i]*(1-ratio)+result[i]*ratio;}}
                int decoded=audio.length/2,emit=frames<Spectral.FRAMES||decoded<frames?decoded:hop;tail=Arrays.copyOfRange(result,emit*2,result.length);for(int i=0;i<emit*2;i++)mixed.writeInt(Integer.reverseBytes(Float.floatToIntBits(result[i])));at+=emit;progress.window(at/44100.,length);if(decoded<frames)break;
            }}
            if(cancel.get())throw new IOException("Stem processing cancelled");AudioJob.run(new String[]{"-y","-v","error","-f","f32le","-ar","44100","-ac","2","-i",raw.toString(),"-af",finishingFilters,"-ar","44100","-ac","2","-c:a","libmp3lame","-b:a","256k",output.toString()},cancel);
        }finally{raw.delete();window.delete();}
    }
    public void close()throws OrtException{try{session.close();}finally{options.close();MODEL_SLOT.release();}}
}
