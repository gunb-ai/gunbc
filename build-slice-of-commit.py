# build-slice identity of a COMMIT (mirrors cli_run/build_slice_identity.rs); usage: slice.py <commit>...
import subprocess,sys,hashlib
def git(*a,inp=None): return subprocess.run(['git',*a],input=inp,capture_output=True,check=True).stdout
P='src/v1/stage0'
for c in sys.argv[1:]:
    ents={}
    for l in git('ls-tree','-r','-z',c).split(b'\0'):
        if l:
            meta,p=l.split(b'\t',1); m,t,o=meta.split(); ents[p.decode()]=(m,o.decode())
    crates=[l.strip() for l in git('show',f'{c}:{P}/linked_partition_crates.generated.txt').decode().split('\n') if l.strip() and not l.strip().startswith('#')]
    files=['Cargo.toml','Cargo.lock','rust-toolchain','rust-toolchain.toml',f'{P}/Cargo.toml',f'{P}/build.rs',f'{P}/linked_partition_crates.generated.txt']
    dirs=['.cargo',P+'/src',*crates]
    sel=sorted({p for p in ents if p in files or any(p.startswith(d.rstrip('/')+'/') for d in dirs)},key=lambda s:s.encode())
    links=[p for p in sel if ents[p][0]==b'120000']
    out=git('cat-file','--batch',inp='\n'.join(ents[p][1] for p in sel).encode()+b'\n')
    h=hashlib.sha256();i=0
    for p in sel:
        n=out.index(b'\n',i); size=int(out[i:n].split()[2]); b=out[n+1:n+1+size]; i=n+2+size
        for x in (p.encode(),b): h.update(str(len(x)).encode()+b'#'+x)
    print(c,'sha256:'+h.hexdigest(),len(sel),'files','LINKS' if links else '')
