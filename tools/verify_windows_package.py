"""Exercise the included tools without any developer tools on PATH."""
import json, os, pathlib, subprocess, sys, tempfile
folder=pathlib.Path(sys.argv[1]).resolve()
env=dict(os.environ);env['PATH']=str(pathlib.Path(os.environ['SystemRoot'])/'System32');env['SDL_AUDIODRIVER']='dummy'
def run(tool,*args):
    result=subprocess.run([str(folder/(tool+'.exe')),*map(str,args)],env=env,capture_output=True,text=True,timeout=60)
    assert result.returncode==0,result.stderr
    return result.stdout
for name in ['mp3-lab','ffmpeg','ffprobe','ffplay']:assert (folder/(name+'.exe')).is_file(),name
for name in ['ffmpeg','ffprobe','ffplay']:run(name,'-version')
run('studio/yt-dlp','--version')
runtime=folder/'studio/stems'
for name in ['amp-stem-worker.exe','onnxruntime.dll','scnet.int8.onnx','vcruntime140.dll','msvcp140.dll']:
    assert (runtime/name).is_file(),name
import array, math
frames=4410
pcm=array.array('f',(0.1*math.sin((i//2)*440*2*math.pi/44100) for i in range(frames*2)))
request=(json.dumps({'version':1,'request_id':'installer','frames':frames,'sample_rate':44100,'channels':2})+'\n').encode()+pcm.tobytes()
worker_env=dict(env);worker_env['ORT_DYLIB_PATH']=str(runtime/'onnxruntime.dll')
result=subprocess.run([str(runtime/'amp-stem-worker.exe'),'--model',str(runtime/'scnet.int8.onnx'),'--provider','cpu','--memory-mib','3072','--requests','1'],input=request,capture_output=True,env=worker_env,timeout=120)
assert result.returncode==0,result.stderr.decode(errors='replace')
header,parts=result.stdout.split(b'\n',1)
assert json.loads(header)['request_id']=='installer' and len(parts)==4*frames*8
values=array.array('f');values.frombytes(parts)
assert all(math.isfinite(v) for v in values)
assert max(abs(sum(values[p*frames*2+i] for p in range(4))-pcm[i]) for i in range(frames*2))<1e-5
with tempfile.TemporaryDirectory() as directory:
    output=pathlib.Path(directory)/'test.mp3'
    run('ffmpeg','-y','-f','lavfi','-i','sine=frequency=440:duration=1','-af','loudnorm=I=-16:TP=-3:LRA=11,volume=-3dB,afade=t=in:d=0.1,afade=t=out:st=0.9:d=0.1,alimiter=limit=0.95:level=0','-c:a','libmp3lame','-b:a','256k',output)
    info=json.loads(run('ffprobe','-v','error','-show_streams','-of','json',output))
    assert info['streams'][0]['codec_name']=='mp3' and info['streams'][0]['bit_rate']=='256000'
    run('ffplay','-nodisp','-autoexit','-loglevel','error',output)
    # Exercise the shipped extractor, HTML media discovery and final transcoder
    # together without external websites or developer tools on PATH.
    import http.server, threading
    wave=pathlib.Path(directory)/'tone.wav'
    run('ffmpeg','-y','-v','error','-f','lavfi','-i','sine=frequency=330:duration=1',wave)
    class Fixture(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            audio=self.path=='/tone.wav'
            data=wave.read_bytes() if audio else b'<html><head><title>MP3 Lab fixture</title></head><body><audio controls src="/tone.wav"></audio></body></html>'
            self.send_response(200);self.send_header('Content-Type','audio/wav' if audio else 'text/html');self.send_header('Content-Length',str(len(data)));self.end_headers();self.wfile.write(data)
        def log_message(self,*args):pass
    server=http.server.ThreadingHTTPServer(('127.0.0.1',0),Fixture)
    serving=threading.Thread(target=server.serve_forever,daemon=True);serving.start()
    try:
        run('studio/yt-dlp','--ignore-config','--no-playlist','--socket-timeout','5','--retries','0','-x','--audio-format','mp3','--audio-quality','256K','--ffmpeg-location',folder,'-o',pathlib.Path(directory)/'download.%(ext)s','--',f'http://127.0.0.1:{server.server_port}/page.html')
        info=json.loads(run('ffprobe','-v','error','-show_streams','-of','json',pathlib.Path(directory)/'download.mp3'))
        assert info['streams'][0]['codec_name']=='mp3' and info['streams'][0]['bit_rate']=='256000'
    finally:server.shutdown();server.server_close();serving.join(timeout=2)
print('Bundled probe, normalization, gain, fades, limiter, 256 kbps MP3 and SDL playback passed with system-only PATH.')
