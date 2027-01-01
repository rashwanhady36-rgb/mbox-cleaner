const {chromium}=require('playwright');const fs=require('fs');
const colors={30:'#000',31:'#e06c75',32:'#6fbf8a',33:'#e0a64a',34:'#61afef',35:'#c678dd',36:'#56c8d8',37:'#d8d8d8',90:'#808080',96:'#7fe0ee'};
const esc=s=>s.replace(/&/g,'&amp;').replace(/</g,'&lt;');
function html(ansi){
  let st={},out='';
  for(const part of ansi.split(/(\x1b\[[0-9;]*m)/)){
    const m=part.match(/^\x1b\[([0-9;]*)m$/);
    if(m){const c=(m[1]||'0').split(';').map(Number);
      for(let i=0;i<c.length;i++){const v=c[i];
        if(v===0)st={};else if(v===1)st.b=1;else if(v===22)st.b=0;else if(v===7)st.r=1;else if(v===27)st.r=0;
        else if(v===39)st.fg=null;else if(v===49)st.bg=null;else if(colors[v])st.fg=colors[v];
        else if(v===38||v===48){const skip=c[i+1]===5?2:4;if(c[i+1]===5&&c[i+2]===6)st[v===38?'fg':'bg']=colors[36];i+=skip;}
        else if(v>=40&&v<=47)st.bg=colors[v-10];}
      continue;}
    if(!part)continue;
    let fg=st.fg||'#e8e6e1',bg=st.bg||'transparent';
    if(st.r){[fg,bg]=[bg==='transparent'?'#101214':bg,fg];}
    out+=`<span style="color:${fg};background:${bg};${st.b?'font-weight:700':''}">${esc(part)}</span>`;
  }
  return out;
}
(async()=>{const b=await chromium.launch();const p=await b.newPage({viewport:{width:960,height:540},deviceScaleFactor:2});
  let list='';let total=0;
  for(const f of fs.readdirSync('frames').filter(f=>f.endsWith('.ansi')).sort()){
    const base='frames/'+f.slice(0,-5);
    await p.setContent(`<!DOCTYPE html><meta charset="utf-8"><style>body{margin:0;width:960px;height:540px;background:#101214;overflow:hidden}
    h1{margin:0;height:62px;line-height:62px;padding:0 30px;font:600 23px system-ui,sans-serif;color:#6fbf8a;border-bottom:1px solid #333}
    pre{margin:0;padding:18px 30px;font:15px/20px "DejaVu Sans Mono",monospace;color:#e8e6e1}</style>
    <h1>${esc(fs.readFileSync(base+'.cap','utf8'))}</h1><pre>${html(fs.readFileSync(base+'.ansi','utf8'))}</pre>`);
    await p.screenshot({path:base+'.png'});
    const sec=+fs.readFileSync(base+'.sec','utf8');total+=sec;
    list+=`file '${base}.png'\nduration ${sec}\n`;
  }
  list+=list.trim().split('\n').slice(-2)[0]+'\n';
  fs.writeFileSync('list.txt',list);console.log(total.toFixed(1)+' seconds');await b.close();})();
