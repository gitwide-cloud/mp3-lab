"""Pin and package MP3 Lab's built-in model, runtime and desktop page downloader."""
import argparse, hashlib, io, pathlib, tarfile, urllib.request, zipfile, json, subprocess, sys, importlib.metadata
import package_stems

ROOT=pathlib.Path(__file__).resolve().parents[1]
PIN='2026.12.06'
DOWNLOADS={
 'windows':('yt-dlp.exe',23634477,'ac8abef21e2c2a6a341cff7969b05497aad40390b22beb5ab1bd1cdcf8792df5'),
 'linux':('yt-dlp_linux',41146552,'babeaad74de6d6457ea026b3934fff8de57e0d65a353d93895957af07c427046'),
 'source':('yt-dlp.tar.gz',6032978,'cab73de8438ec1e56bd7bc50d7924e56cce46a75927cd58c5ea9ca8ad0676e4f')}
def checked(url,size,digest):
    return package_stems.checked(fetch(url,size),package_stems.Asset(url,size,digest))
def fetch(url,limit=100_000_000):
    with urllib.request.urlopen(urllib.request.Request(url,headers={'User-Agent':'MP3-Lab-builder/0.3'}),timeout=180) as r:
        data=r.read(limit+1)
    if len(data)>limit:raise ValueError('Build download exceeded bound')
    return data
def model():return package_stems.fetch_asset(package_stems.MODEL)
def main():
    parser=argparse.ArgumentParser();parser.add_argument('platform',choices=['windows','linux','android']);args=parser.parse_args()
    if args.platform=='android':
        assets=ROOT/'android/app/src/main/assets';(assets/'models').mkdir(parents=True,exist_ok=True);(assets/'licenses').mkdir(exist_ok=True)
        (assets/'models/scnet.int8.onnx').write_bytes(model())
        (assets/'licenses/SCNet-MIT.txt').write_bytes(package_stems.fetch_asset(package_stems.MODEL_LICENSE))
        for name in ['LICENSE','ThirdPartyNotices.txt']:
            (assets/'licenses'/('ONNXRuntime-'+name+'.txt')).write_bytes(fetch('https://raw.githubusercontent.com/microsoft/onnxruntime/v1.22.0/'+name))
        (assets/'licenses/AMP-Verse-MIT.txt').write_bytes((ROOT/'third-party/amp-verse/LICENSE').read_bytes())
        return
    platform=args.platform;stage=ROOT/'studio-runtime';stage.mkdir(exist_ok=True)
    worker=ROOT/'desktop/target/release'/('amp-stem-worker.exe' if platform=='windows' else 'amp-stem-worker')
    stem_dir=stage/'stems'
    if not stem_dir.exists():package_stems.package(worker,stem_dir,platform+'-x64')
    if platform=='windows':
        import os, shutil
        # ONNX Runtime uses the Microsoft C++ CRT. Ship the licensed app-local
        # redistributable DLLs instead of assuming another app installed them.
        candidates=list(pathlib.Path('C:/Program Files/Microsoft Visual Studio').glob('*/*/VC/Redist/MSVC/*/x64/Microsoft.VC143.CRT'))
        explicit=os.environ.get('VCToolsRedistDir')
        if explicit:candidates+=list(pathlib.Path(explicit).glob('x64/Microsoft.VC143.CRT'))
        candidates=[p for p in candidates if (p/'vcruntime140.dll').is_file() and (p/'msvcp140.dll').is_file()]
        if not candidates:raise ValueError('Microsoft app-local C++ redistributables required for Windows packaging')
        runtime=sorted(candidates)[-1]
        for dll in runtime.glob('*.dll'):shutil.copy2(dll,stem_dir/dll.name)
        (stem_dir/'LICENSES/Microsoft-CRT-NOTICE.txt').write_text('Microsoft Visual C++ app-local runtime redistributables. Copyright Microsoft Corporation. Distributed under the Visual Studio redistribution terms: https://learn.microsoft.com/cpp/windows/redistributing-visual-cpp-files\n',encoding='utf-8')
        manifest=json.loads((stem_dir/'module.json').read_text())
        manifest['payload_files']=[{'path':p.relative_to(stem_dir).as_posix(),'bytes':p.stat().st_size,'sha256':hashlib.sha256(p.read_bytes()).hexdigest()} for p in sorted(stem_dir.rglob('*')) if p.is_file() and p.name!='module.json']
        manifest['payload_bytes']=sum(p['bytes'] for p in manifest['payload_files']);manifest['file_count']=len(manifest['payload_files'])+1
        (stem_dir/'module.json').write_bytes(package_stems.encode_manifest(manifest))
    name,size,digest=DOWNLOADS['source'];source=checked(f'https://github.com/yt-dlp/yt-dlp/releases/download/{PIN}/{name}',size,digest)
    build=ROOT/'dist/downloader-build';build.mkdir(parents=True,exist_ok=True)
    source_file=build/name;source_file.write_bytes(source)
    # Build a minimal, independent extractor. Upstream all-in-one binaries also
    # bundle optional copyleft libraries which MP3 Lab neither uses nor needs.
    subprocess.run([sys.executable,'-m','pip','install','--disable-pip-version-check','pyinstaller==6.16.0'],check=True)
    subprocess.run([sys.executable,'-m','pip','install','--disable-pip-version-check','--no-deps',str(source_file)],check=True)
    entry=build/'download_entry.py';entry.write_text('import yt_dlp\nif __name__ == "__main__": yt_dlp.main()\n',encoding='utf-8')
    args=[sys.executable,'-m','PyInstaller','--noconfirm','--clean','--onefile','--name','yt-dlp','--distpath',str(stage),'--workpath',str(build/'work'),'--specpath',str(build),'--collect-submodules','yt_dlp']
    for module in ['mutagen','readline','curl_cffi','Crypto','Cryptodome','brotli','brotlicffi','websockets','requests','urllib3','certifi','xattr']:
        args+=['--exclude-module',module]
    subprocess.run(args+[str(entry)],check=True)
    downloader=stage/('yt-dlp.exe' if platform=='windows' else 'yt-dlp');downloader.chmod(0o755)
    subprocess.run([str(downloader),'--version'],check=True,timeout=30)
    notices=stage/'licenses';notices.mkdir(exist_ok=True)
    with tarfile.open(fileobj=io.BytesIO(source),mode='r:gz') as archive:
        for member in archive.getmembers():
            if member.isfile() and pathlib.PurePosixPath(member.name).name in ['LICENSE','THIRD_PARTY_LICENSES.txt']:
                (notices/('yt-dlp-'+pathlib.PurePosixPath(member.name).name)).write_bytes(archive.extractfile(member).read())
    # This custom binary excludes the optional dependencies listed in upstream's
    # all-in-one binary notice. Keep an explicit build inventory rather than
    # pretending that upstream binary's license list describes our payload.
    (notices/'Downloader-BUILD.json').write_text(json.dumps({'yt_dlp_source_sha256':digest,'yt_dlp':PIN,'python':sys.version,'pyinstaller':'6.16.0','excluded_optional_libraries':['mutagen','readline','curl_cffi','Crypto','Cryptodome','brotli','brotlicffi','websockets','requests','urllib3','certifi','xattr']},indent=2),encoding='utf-8')
    python_version='.'.join(map(str,sys.version_info[:3]))
    (notices/'Python-LICENSE.txt').write_bytes(fetch(f'https://raw.githubusercontent.com/python/cpython/v{python_version}/LICENSE'))
    (notices/'PyInstaller-COPYING.txt').write_bytes(fetch('https://raw.githubusercontent.com/pyinstaller/pyinstaller/v6.16.0/COPYING.txt'))
    out=ROOT/'dist';out.mkdir(exist_ok=True)
    with zipfile.ZipFile(out/'studio-third-party-sources.zip','w',zipfile.ZIP_DEFLATED) as z:
        z.writestr('yt-dlp-'+PIN+'.tar.gz',source)
        for folder in [ROOT/'vendor/amp-stem-worker',ROOT/'third-party/amp-verse',notices,stem_dir/'LICENSES']:
            for p in folder.rglob('*'):
                if p.is_file() and 'target' not in p.parts:z.write(p,'sources/'+p.relative_to(ROOT).as_posix())
        z.write(ROOT/'desktop/Cargo.lock','sources/desktop/Cargo.lock')
        z.writestr('SOURCES.json',json.dumps({'yt-dlp':{'tag':PIN,'sha256':digest},'model':package_stems.MODEL.__dict__,'runtime':package_stems.RUNTIMES[platform+'-x64'][0].__dict__},indent=2))
    print('Built-in stem runtime/model and downloader packaged with notices and sources.')
if __name__=='__main__':main()
