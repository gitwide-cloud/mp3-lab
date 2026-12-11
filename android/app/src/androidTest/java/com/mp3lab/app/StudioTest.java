package com.mp3lab.app;

import androidx.test.ext.junit.runners.AndroidJUnit4;
import androidx.test.platform.app.InstrumentationRegistry;
import com.arthenica.ffmpegkit.*;
import org.junit.Test;
import org.junit.runner.RunWith;
import java.io.*;
import java.util.*;
import static org.junit.Assert.*;

@RunWith(AndroidJUnit4.class)
public class StudioTest {
    @Test public void restoredCompletedResultSavesToPlayableAndroidDocument()throws Exception{
        android.app.Instrumentation instrumentation=InstrumentationRegistry.getInstrumentation();
        MainActivity a=(MainActivity)instrumentation.startActivitySync(new android.content.Intent(instrumentation.getTargetContext(),MainActivity.class).addFlags(android.content.Intent.FLAG_ACTIVITY_NEW_TASK));
        File source=File.createTempFile("result-fixture-",".mp3",a.getFilesDir());android.net.Uri destination=null;
        try{
            assertTrue(ReturnCode.isSuccess(FFmpegKit.executeWithArguments(new String[]{"-y","-v","error","-f","lavfi","-i","sine=frequency=660:duration=1","-c:a","libmp3lame","-b:a","256k",source.toString()}).getReturnCode()));byte[] original=java.nio.file.Files.readAllBytes(source.toPath());
            assertTrue(a.getSharedPreferences("studio-tools",0).edit().putString("result",source.getName()).commit());
            android.content.ContentValues values=new android.content.ContentValues();values.put(android.provider.MediaStore.MediaColumns.DISPLAY_NAME,"MP3-Lab-result-test.mp3");values.put(android.provider.MediaStore.MediaColumns.MIME_TYPE,"audio/mpeg");destination=a.getContentResolver().insert(android.provider.MediaStore.Downloads.EXTERNAL_CONTENT_URI,values);assertNotNull(destination);final android.net.Uri selected=destination;
            instrumentation.runOnMainSync(()->{StudioTools restored=new StudioTools(a);assertEquals(source,restored.result);assertNull(restored.pendingExport);restored.export(selected);});
            long deadline=android.os.SystemClock.uptimeMillis()+10000;while(a.busy&&android.os.SystemClock.uptimeMillis()<deadline)Thread.sleep(25);assertFalse(a.busy);instrumentation.waitForIdleSync();
            android.media.MediaPlayer player=new android.media.MediaPlayer();try{player.setDataSource(a,destination);player.prepare();assertEquals(1000,player.getDuration(),150);player.start();assertTrue(player.isPlaying());}finally{player.release();}
            assertArrayEquals(original,java.nio.file.Files.readAllBytes(source.toPath()));
        }finally{if(destination!=null)a.getContentResolver().delete(destination,null,null);a.getSharedPreferences("studio-tools",0).edit().remove("result").commit();source.delete();instrumentation.runOnMainSync(a::finish);}
    }
    @Test public void workspaceControlsRenderAtPhoneWidth()throws Exception{
        android.app.Instrumentation instrumentation=InstrumentationRegistry.getInstrumentation();
        MainActivity a=(MainActivity)instrumentation.startActivitySync(new android.content.Intent(instrumentation.getTargetContext(),MainActivity.class).addFlags(android.content.Intent.FLAG_ACTIVITY_NEW_TASK));
        try{for(int tab=0;tab<4;tab++){final int selected=tab;instrumentation.runOnMainSync(()->a.showWorkspace(selected));instrumentation.waitForIdleSync();Thread.sleep(100);instrumentation.runOnMainSync(()->{a.root.jumpDrawablesToCurrentState();assertTrue(a.root.getWidth()>0);android.graphics.Bitmap image=android.graphics.Bitmap.createBitmap(a.root.getWidth(),a.root.getHeight(),android.graphics.Bitmap.Config.ARGB_8888);a.root.draw(new android.graphics.Canvas(image));String folder=InstrumentationRegistry.getArguments().getString("additionalTestOutputDir",a.getExternalFilesDir(null).toString());try(FileOutputStream out=new FileOutputStream(new File(folder,"studio-android-"+selected+".png"))){image.compress(android.graphics.Bitmap.CompressFormat.PNG,100,out);}catch(Exception error){throw new RuntimeException(error);}finally{image.recycle();}});}}finally{instrumentation.runOnMainSync(a::finish);}
    }
    @Test public void actualStemModelSeparatesAndReconstructs()throws Exception{
        android.content.Context context=InstrumentationRegistry.getInstrumentation().getTargetContext();float[] pcm=new float[44100*2];for(int i=0;i<44100;i++)pcm[i*2]=pcm[i*2+1]=(float)(.1*Math.sin(i*440*Math.PI*2/44100));
        try(StemEngine engine=new StemEngine(context)){float[][] parts=engine.separate(pcm);assertEquals(4,parts.length);double vocalEnergy=0;for(int i=0;i<pcm.length;i++){float sum=0;for(float[] p:parts){assertEquals(pcm.length,p.length);assertTrue(Float.isFinite(p[i]));sum+=p[i];}assertEquals(pcm[i],sum,1e-5);vocalEnergy+=parts[0][i]*parts[0][i];}assertTrue("Model must estimate a component",vocalEnergy>1e-12);
            File cache=context.getCacheDir(),source=new File(cache,"stem-source.wav"),out=new File(cache,"no-vocals.mp3");
            try{assertTrue(ReturnCode.isSuccess(FFmpegKit.executeWithArguments(new String[]{"-y","-v","error","-f","lavfi","-i","sine=frequency=440:duration=1",source.toString()}).getReturnCode()));byte[] before=java.nio.file.Files.readAllBytes(source.toPath());engine.render(source,0,1,new float[]{0,1,1,1},out,cache,new java.util.concurrent.atomic.AtomicBoolean(),(d,t)->{});StudioTools.verify(out);assertArrayEquals(before,java.nio.file.Files.readAllBytes(source.toPath()));}finally{source.delete();out.delete();}
        }
    }
    @Test public void spectralAdapterRoundtripMatchesNativeContract(){
        float[] pcm=new float[8000];double mean=0;for(int i=0;i<4000;i++){pcm[i*2]=(float)(.2*Math.sin(i*.1));pcm[i*2+1]=(float)(.1*Math.cos(i*.05));mean+=(pcm[i*2]+(double)pcm[i*2+1])/2;}mean/=4000;
        Spectral.Input spectrum=Spectral.analyze(pcm);java.nio.FloatBuffer planes=java.nio.FloatBuffer.allocate(16*Spectral.PLANE);planes.put(spectrum.values);float[] result=Spectral.synthesize(planes,0,4000,spectrum.scale);for(int i=0;i<pcm.length;i++)assertEquals(pcm[i]-mean,result[i],2e-6);
    }
    @Test public void multitrackExportsOverlappingTrimmedAudioAndRejectsBadProjects()throws Exception{
        File dir=InstrumentationRegistry.getInstrumentation().getTargetContext().getCacheDir(),source=new File(dir,"studio-source.wav"),out=new File(dir,"studio-mix.mp3");out.delete();
        try{
            assertTrue(ReturnCode.isSuccess(FFmpegKit.executeWithArguments(new String[]{"-y","-v","error","-f","lavfi","-i","sine=frequency=440:duration=2",source.toString()}).getReturnCode()));
            ArrayList<MobileTimeline.Clip> clips=new ArrayList<>();for(int i=0;i<2;i++){MobileTimeline.Clip c=new MobileTimeline.Clip();c.file=source;c.duration=2;c.in=.25;c.out=1.25;c.position=.5;c.lane=i;c.gain=-6;c.fadeIn=.1;c.fadeOut=.1;clips.add(c);}
            FFmpegSession render=FFmpegKit.executeWithArguments(MobileTimeline.arguments(clips,out));assertTrue(render.getAllLogsAsString(),ReturnCode.isSuccess(render.getReturnCode()));StudioTools.verify(out);MediaInformation info=FFprobeKit.getMediaInformation(out.toString()).getMediaInformation();assertNotNull(info);assertEquals(1.5,Double.parseDouble(info.getDuration()),.1);assertEquals(256000,Long.parseLong(info.getStreams().get(0).getBitrate()));assertTrue(source.isFile());clips.get(0).out=0;try{MobileTimeline.arguments(clips,out);fail("Invalid clip must not render");}catch(IOException expected){}
        }finally{source.delete();out.delete();}
    }
}
