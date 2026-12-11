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
    @Test public void actualStemModelSeparatesAndReconstructs()throws Exception{
        android.content.Context context=InstrumentationRegistry.getInstrumentation().getTargetContext();float[] pcm=new float[44100*2];for(int i=0;i<44100;i++)pcm[i*2]=pcm[i*2+1]=(float)(.1*Math.sin(i*440*Math.PI*2/44100));
        try(StemEngine engine=new StemEngine(context)){float[][] parts=engine.separate(pcm);assertEquals(4,parts.length);double vocalEnergy=0;for(int i=0;i<pcm.length;i++){float sum=0;for(float[] p:parts){assertEquals(pcm.length,p.length);assertTrue(Float.isFinite(p[i]));sum+=p[i];}assertEquals(pcm[i],sum,1e-5);vocalEnergy+=parts[0][i]*parts[0][i];}assertTrue("Model must estimate a component",vocalEnergy>1e-12);}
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
