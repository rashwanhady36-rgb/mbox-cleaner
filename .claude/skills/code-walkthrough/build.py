import re,html,sys,glob,pathlib
from collections import Counter
sys.dont_write_bytecode=True
here=pathlib.Path(__file__).resolve().parent
sys.path.insert(0,str(here))
from notes import F,FLOWS,RUST
root=here.parents[2]
repo=str(root)+'/'
def grab(path,name,nth):
    L=open(repo+path).read().split('#[cfg(test)]')[0].split('\n')
    hits=[]
    for i,l in enumerate(L):
        if re.match(r'\s*(pub )?(const )?fn '+name+r'\b',l):
            ind=len(l)-len(l.lstrip()); 
            # skip bodiless trait signatures
            j=i
            while not L[j].rstrip().endswith(('{',';')): j+=1
            if L[j].rstrip().endswith(';'): continue
            k=j
            while not (L[k].startswith(' '*ind+'}') ) : k+=1
            s=i
            while s and L[s-1].strip().startswith(('///','#[')): s-=1
            hits.append((i+1,'\n'.join(x[ind:] for x in L[s:k+1])))
    return hits[nth]
KW=set('fn let mut pub use mod struct enum impl trait for in while loop if else match return const self Self dyn where as'.split())
def hl(code):
    out=''
    for t in re.split(r'(//[^\n]*|b?"(?:\\.|[^"\\])*"|\b[A-Za-z_]\w*\b)',code):
        if not t: continue
        e=html.escape(t,quote=False)
        if t.startswith('//'): out+=f'<i>{e}</i>'
        elif t.startswith(('"','b"')): out+=f'<s>{e}</s>'
        elif t in KW: out+=f'<b>{e}</b>'
        else: out+=e
    return out
def layer(p): return 'main' if p=='src/main.rs' else p.split('/')[1]
NAME={}; cards={}
for key,path,name,nth,what,notes in F:
    line,code=grab(path,name,nth)
    NAME[key]=(name+'()',layer(path))
    n=''.join(f'<li>{x}</li>' for x in notes)
    cards.setdefault(path,[]).append(f'<article class="fn {layer(path)}" id="f-{key}"><h3><code>{name}()</code><small>{path}:{line}</small></h3><p>{what}</p><pre>{hl(code)}</pre>'+(f'<div class="rust"><h4>Rust for a JavaScript reader</h4><ul>{n}</ul></div>' if n else '')+'</article>')
# Every function outside the tests needs a card, or the page is incomplete.
# Counted, because one file can have two functions of the same name.
carded=Counter((p,n) for _,p,n,*_ in F)
found=Counter((f[len(repo):],m) for f in glob.glob(repo+'src/**/*.rs',recursive=True)
       for m in re.findall(r'^\s*(?:pub )?(?:const )?fn (\w+)',open(f).read().split('#[cfg(test)]')[0],re.M)
       if not f.endswith('ports.rs'))
if found-carded: sys.exit(f'add these to notes.py: {sorted((found-carded).elements())}')
order=[('src/main.rs','The entry point'),('src/app/mod.rs','Use cases'),('src/infra/mbox.rs','Reading the mbox'),('src/infra/sqlite.rs','The database'),('src/infra/export.rs','Writing the files'),('src/domain/cleanup.rs','Cleanup rules'),('src/domain/message.rs','Message types'),('src/ui/mod.rs','Screen helpers'),('src/ui/report.rs','The report'),('src/ui/tui.rs','The screen')]
fnhtml=''.join(f'<section><h2>{t} <small>{p}</small></h2>{"".join(cards[p])}</section>' for p,t in order)
toc=''.join(f'<a href="#s-{i}">{p[4:]}</a>' for i,(p,t) in enumerate(order))
for i,(p,t) in enumerate(order): fnhtml=fnhtml.replace(f'<section><h2>{t} <small>{p}',f'<section id="s-{i}"><h2>{t} <small>{p}',1)
flows=''
for fid,title,cmd,steps in FLOWS:
    rows=''.join(f'<li style="--d:{d}"><a class="{NAME[k][1]}" href="#f-{k}"><code>{NAME[k][0]}</code><em>{NAME[k][1]}</em></a><span>{note}</span></li>' for d,k,note in steps)
    flows+=f'<section id="flow-{fid}"><h2>{title}</h2><p class="cmd">{html.escape(cmd)}</p><ol class="tree">{rows}</ol></section>'
flowtoc=''.join(f'<a href="#flow-{f[0]}">{f[1]}</a>' for f in FLOWS)
rust=''.join(f'<article class="r"><h3><code>{html.escape(a)}</code><small>like {html.escape(b)}</small></h3><pre>{html.escape(c)}</pre></article>' for a,b,c in RUST)
page=(here/'template.html').read_text()
for k,v in {'FLOWS':flows,'FLOWTOC':flowtoc,'FNS':fnhtml,'TOC':toc,'RUST':rust}.items(): page=page.replace('{{'+k+'}}',v)
out=root/'target/walkthrough/index.html'
out.parent.mkdir(parents=True,exist_ok=True)
out.write_text(page)
print(out.relative_to(root))
