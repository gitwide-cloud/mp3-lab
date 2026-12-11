package com.mp3lab.app;
import com.sun.net.httpserver.HttpServer;
import org.junit.Test;
import java.io.*;
import java.net.*;
import static org.junit.Assert.*;

public class DirectAudioTest {
    @Test public void transferCompletesAndCancellationStopsBeforePublishing()throws Exception{
        HttpServer server=HttpServer.create(new InetSocketAddress("127.0.0.1",0),0);byte[] fixture=new byte[262144];for(int i=0;i<fixture.length;i++)fixture[i]=(byte)i;
        server.createContext("/fixture.mp3",exchange->{exchange.getResponseHeaders().add("Content-Type","audio/mpeg");exchange.sendResponseHeaders(200,fixture.length);try(OutputStream out=exchange.getResponseBody()){out.write(fixture);}});
        server.createContext("/page.mp3",exchange->{exchange.getResponseHeaders().add("Content-Type","text/html");exchange.sendResponseHeaders(200,4);try(OutputStream out=exchange.getResponseBody()){out.write("page".getBytes());}});server.start();
        try{String base="http://127.0.0.1:"+server.getAddress().getPort();DirectAudio transfer=new DirectAudio();ByteArrayOutputStream out=new ByteArrayOutputStream();assertEquals(fixture.length,transfer.fetch(base+"/fixture.mp3",out,(a,b)->{}));assertArrayEquals(fixture,out.toByteArray());
            DirectAudio cancelled=new DirectAudio();try{cancelled.fetch(base+"/fixture.mp3",new ByteArrayOutputStream(),(a,b)->cancelled.cancel());fail("Cancellation must fail the transfer");}catch(IOException expected){}
            try{new DirectAudio().fetch(base+"/page.mp3",new ByteArrayOutputStream(),(a,b)->{});fail("HTML is not audio");}catch(IOException expected){}
        }finally{server.stop(0);}
    }
}
