package com.mp3lab.app;

import android.content.Intent;
import android.media.*;
import android.net.Uri;
import android.widget.*;
import com.arthenica.ffmpegkit.*;
import java.io.*;
import java.util.concurrent.atomic.AtomicBoolean;

/** MP3 Lab-owned downloader and stem workspace; no external AMP activity/service. */
final class StudioTools {
    static final int SAVE_RESULT=20;
    final MainActivity a;final float[] levels={1,1,1,1};final SeekBar[] knobs=new SeekBar[4];
    AtomicBoolean cancel=new AtomicBoolean();DirectAudio transfer;File result,pendingExport;MediaPlayer preview;TextView message;EditText url;
    StudioTools(MainActivity a){this.a=a;android.content.SharedPreferences saved=a.getSharedPreferences("studio-tools",0);String name=saved.getString("result","");if(MobileTimeline.basename(name)){File file=new File(a.getFilesDir(),name);if(file.isFile())result=file;}for(int i=0;i<4;i++){float value=saved.getFloat("level-"+i,1);levels[i]=Float.isFinite(value)&&value>=0&&value<=2?value:1;}}
    void report(String text){a.report(text);a.handler.post(()->{if(message!=null)message.setText(text);});}
    void attach(){
        LinearLayout stems=a.column();a.add(stems,a.label("Real four-source separation. Uses the bundled SCNet model on this phone. Select up to 10 minutes in Single Track first.",14,0xffb0bac5));
        a.button(stems,"Remove vocals",v->preset(new float[]{0,1,1,1}));a.button(stems,"Vocals only",v->preset(new float[]{1,0,0,0}));
        String[] names={"Vocals","Drums","Bass","Other instruments"};for(int i=0;i<4;i++){final int index=i;a.add(stems,a.label(names[i],15,0xfff0f0ed));knobs[i]=a.seek(stems,(int)(levels[i]*500),p->{levels[index]=p/500f;a.getSharedPreferences("studio-tools",0).edit().putFloat("level-"+index,levels[index]).apply();});}
        a.button(stems,"Process selected clip",v->stems());a.addSection("Stems / vocal removal",stems);
        LinearLayout downloader=a.column();a.add(downloader,a.label("Direct HTTPS audio links: MP3, WAV, FLAC, M4A, OGG, Opus or AAC. Page links need a site provider; this mobile build does not extract web pages. Download only audio you have permission to use.",14,0xffb0bac5));url=new EditText(a);url.setSingleLine(true);url.setHint("https://…/song.mp3");url.setTextColor(0xfff0f0ed);url.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_VARIATION_URI);a.add(downloader,url);a.button(downloader,"Download audio",v->download());a.addSection("Downloader",downloader);
        LinearLayout completed=a.column();message=a.label(result==null?"No processed/downloaded result yet.":"Completed audio restored. Preview, save or open it.",14,0xffb0bac5);a.add(completed,message);a.button(completed,"Preview result",v->preview());a.button(completed,"Stop / cancel",v->{cancel.set(true);if(transfer!=null)transfer.cancel();stopPreview();report("Cancellation requested. Original audio and edits are retained.");});a.button(completed,"Save result MP3…",v->{if(result==null||a.busy)return;pendingExport=result;a.startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("audio/mpeg").putExtra(Intent.EXTRA_TITLE,"MP3 Lab Result.mp3"),SAVE_RESULT);});a.button(completed,"Open result in Single Track",v->{if(result!=null&&!a.busy)new android.app.AlertDialog.Builder(a).setTitle("Open result?").setMessage("This replaces the current editing session. Export your current edit first if you want to keep it. Original source files stay unchanged.").setPositiveButton("Open result",(d,w)->{a.showWorkspace(0);a.load(Uri.fromFile(result));}).setNegativeButton("Keep editing",null).show();});a.addSection("Completed audio",completed);
    }
    void preset(float[] values){for(int i=0;i<4;i++){levels[i]=values[i];knobs[i].setProgress((int)(values[i]*500));a.getSharedPreferences("studio-tools",0).edit().putFloat("level-"+i,levels[i]).apply();}}
    void adopt(File file,String label){a.handler.post(()->{a.busy=false;if(a.isDestroyed()){file.delete();return;}if(result!=null)result.delete();result=file;a.getSharedPreferences("studio-tools",0).edit().putString("result",file.getName()).apply();report(label+". Preview, save it, or open it in Single Track.");});}
    void stems(){
        if(a.input==null||a.busy)return;if(a.end-a.start<=0||a.end-a.start>600){report("Choose a clip between 0 and 10 minutes for mobile stems.");return;}
        a.stop();stopPreview();a.busy=true;cancel=new AtomicBoolean();AtomicBoolean token=cancel;File source=a.input;double start=a.start,length=a.end-a.start;float[] balance=levels.clone();String effects=a.filters();report("Separating selected audio into vocals, drums, bass and other…");
        new Thread(()->{File output=null;try{output=File.createTempFile("stem-result-",".mp3",a.getFilesDir());try(StemEngine engine=new StemEngine(a)){engine.render(source,start,length,balance,output,a.getCacheDir(),token,(done,total)->report("Stems: "+a.time(done)+" / "+a.time(total)),effects);}verify(output);if(token.get())throw new IOException("Cancelled");adopt(output,"Stem processing complete");}catch(Exception error){if(output!=null)output.delete();a.busy=false;report("Stems: "+error.getMessage());}},"MP3 Lab stems").start();
    }
    void download(){
        if(a.busy)return;String address=url.getText().toString().trim();if(!address.startsWith("https://")){report("Use a direct HTTPS audio URL.");return;}a.busy=true;cancel=new AtomicBoolean();AtomicBoolean token=cancel;transfer=new DirectAudio();DirectAudio downloader=transfer;report("Downloading audio…");
        new Thread(()->{File source=null,output=null;try{source=File.createTempFile("download-",".audio",a.getCacheDir());try(FileOutputStream out=new FileOutputStream(source)){downloader.fetch(address,out,(bytes,total)->report("Downloaded "+bytes/1024+" KiB"));out.getFD().sync();}if(token.get())throw new IOException("Cancelled");output=File.createTempFile("download-result-",".mp3",a.getFilesDir());AudioJob.run(new String[]{"-y","-v","error","-i",source.toString(),"-map","0:a:0","-vn","-ar","44100","-ac","2","-c:a","libmp3lame","-b:a","256k",output.toString()},token);verify(output);adopt(output,"Download complete");}catch(Exception error){if(output!=null)output.delete();a.busy=false;report("Download: "+error.getMessage());}finally{if(source!=null)source.delete();transfer=null;}},"MP3 Lab download").start();
    }
    static void verify(File file)throws Exception{MediaMetadataRetriever metadata=new MediaMetadataRetriever();try{metadata.setDataSource(file.toString());String ms=metadata.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION);if(ms==null||Long.parseLong(ms)<=0)throw new IOException("Result has no playable audio");}finally{metadata.release();}}
    void preview(){if(result==null||a.busy)return;try{a.stop();stopPreview();if(a.timeline!=null)a.timeline.stop();if(!a.focusPreview())throw new IOException("Audio is in use; try preview again");preview=new MediaPlayer();preview.setDataSource(result.toString());preview.setOnPreparedListener(p->{if(a.foreground&&preview==p)p.start();else stopPreview();});preview.setOnCompletionListener(p->stopPreview());preview.prepareAsync();}catch(Exception error){stopPreview();report("Preview: "+error.getMessage());}}
    void stopPreview(){if(preview!=null){try{preview.stop();}catch(Exception ignored){}preview.release();preview=null;}a.releasePreviewFocus();}
    void export(Uri uri){File source=pendingExport;pendingExport=null;if(source==null||a.busy)return;a.busy=true;new Thread(()->{try{try(InputStream in=new FileInputStream(source);OutputStream out=a.getContentResolver().openOutputStream(uri,"wt")){if(out==null)throw new IOException("Output unavailable");MainActivity.copy(in,out);out.flush();}MediaMetadataRetriever metadata=new MediaMetadataRetriever();try{metadata.setDataSource(a,uri);String ms=metadata.extractMetadata(MediaMetadataRetriever.METADATA_KEY_DURATION);if(ms==null||Long.parseLong(ms)<=0)throw new IOException("Saved file is not playable");}finally{metadata.release();}report("Saved and verified 256 kbps result MP3");}catch(Exception error){report("Save: "+error.getMessage());}finally{a.busy=false;}},"MP3 Lab result export").start();}
    void close(){cancel.set(true);if(transfer!=null)transfer.cancel();stopPreview();/* Completed result is retained until explicitly replaced; never delete an export in progress. */}
}
