package com.mp3lab.app;
import org.junit.Test;
import java.io.*;
import java.net.*;
import static org.junit.Assert.*;
public class DirectAudioTest {
 @Test public void transferCompletesAndCancellationStopsBeforePublishing()throws Exception{
  ServerSocket server=new ServerSocket(0,3,InetAddress.getByName("127.0.0.1"));byte[] fixture=new byte[262144];for(int i=0;i<fixture.length;i++)fixture[i]=(byte)i;
  Thread serving=new Thread(()->{for(int request=0;request<3;request++){try(Socket socket=server.accept()){
   BufferedReader input=new BufferedReader(new InputStreamReader(socket.getInputStream()));String first=input.readLine(),line;while((line=input.readLine())!=null&&!line.isEmpty()){}boolean page=first!=null&&first.contains("/page.mp3");byte[] bytes=page?new byte[]{1,2,3,4}:fixture;OutputStream out=socket.getOutputStream();out.write(("HTTP/1.1 200 OK\r\nContent-Type: "+(page?"text/html":"audio/mpeg")+"\r\nContent-Length: "+bytes.length+"\r\nConnection: close\r\n\r\n").getBytes("US-ASCII"));out.write(bytes);out.flush();
  }catch(IOException ignored){if(server.isClosed())return;}}},"HTTP audio fixture");serving.setDaemon(true);serving.start();
  try{String base="http://127.0.0.1:"+server.getLocalPort();DirectAudio transfer=new DirectAudio();ByteArrayOutputStream out=new ByteArrayOutputStream();assertEquals(fixture.length,transfer.fetch(base+"/fixture.mp3",out,(a,b)->{}));assertArrayEquals(fixture,out.toByteArray());
   DirectAudio cancelled=new DirectAudio();try{cancelled.fetch(base+"/fixture.mp3",new ByteArrayOutputStream(),(a,b)->cancelled.cancel());fail("Cancellation must fail the transfer");}catch(IOException expected){}
   try{new DirectAudio().fetch(base+"/page.mp3",new ByteArrayOutputStream(),(a,b)->{});fail("HTML is not audio");}catch(IOException expected){}
  }finally{server.close();serving.join(1000);}
 }
}
