import json, pathlib, subprocess, sys, zipfile
root=pathlib.Path(__file__).resolve().parents[1]
platform=sys.argv[1]
metadata=json.loads(subprocess.check_output(['cargo','metadata','--locked','--format-version','1'],cwd=root/'desktop'))
worker_metadata=json.loads(subprocess.check_output(['cargo','metadata','--locked','--format-version','1','--manifest-path',str(root/'vendor/amp-stem-worker/Cargo.toml')]))
metadata['packages']=list({p['id']:p for p in metadata['packages']+worker_metadata['packages']}.values())
with zipfile.ZipFile(root/f'mp3-lab-{platform}.zip','w',zipfile.ZIP_DEFLATED,strict_timestamps=False) as z:
    binary='mp3-lab.exe' if platform=='windows' else 'mp3-lab'
    z.write(root/'desktop/target/release'/binary,binary)
    for name in ['README.md','LICENSE','THIRD_PARTY_NOTICES.md']:z.write(root/name,name)
    z.write(root/'desktop/Cargo.lock','Cargo.lock')
    z.write(root/'assets/fonts/OFL.txt','licenses/Arimo-OFL.txt')
    if platform=='windows':
        z.write(root/'assets/mp3-lab.ico','mp3-lab.ico')
        for f in (root/'windows-runtime').rglob('*'):
            if f.is_file():z.write(f,f.relative_to(root/'windows-runtime').as_posix())
    for f in (root/"studio-runtime").rglob("*"):
        if f.is_file():z.write(f,"studio/"+f.relative_to(root/"studio-runtime").as_posix())
    if platform=='windows':
        # App-local CRT for the GUI as well as the separately supervised worker.
        for f in (root/'studio-runtime/stems').glob('*.dll'):
            if f.name.lower()!='onnxruntime.dll':z.write(f,f.name)
    index=[]
    for p in metadata['packages']:
        base=pathlib.Path(p['manifest_path']).parent
        index.append({'name':p['name'],'version':p['version'],'license':p['license'],'repository':p['repository']})
        for f in base.rglob('*'):
            if f.is_file() and any(f.name.upper().startswith(s) for s in ['LICENSE','COPYING','NOTICE','COPYRIGHT']):
                z.write(f,f"licenses/{p['name']}-{p['version']}/{f.relative_to(base).as_posix()}")
    z.writestr('licenses/dependencies.json',json.dumps(index,indent=2))
if platform=='windows':
    with zipfile.ZipFile(root/'mp3-lab-windows.zip') as z:z.extractall(root/'windows-package')
