function copies(root) {
  for (const pre of root.querySelectorAll('pre')) {
    const text = pre.textContent;
    const b = document.createElement('button');
    b.textContent = 'Copy';
    b.onclick = async () => {
      try { await navigator.clipboard.writeText(text); b.textContent = 'Copied'; }
      catch { const r = document.createRange(); r.selectNodeContents(pre.firstChild); getSelection().removeAllRanges(); getSelection().addRange(r); b.textContent='Selected'; }
      setTimeout(() => b.textContent='Copy',1800);
    };
    pre.append(b);
  }
}
copies(document);
const canvas = document.querySelector('canvas');
if (canvas) {
  const c=canvas.getContext('2d'), ratio=document.querySelector('#ratio');
  function plot() {
    c.clearRect(0,0,960,840);
    c.fillStyle='#b3b8ad';
    for(let x=0;x<960;x+=24) for(let y=0;y<840;y+=24) c.fillRect(x,y,2,2);
    for(let j=0;j<32;j++){
      c.beginPath();
      for(let k=0;k<=1600;k++){
        const t=k*Math.PI/800, a=Number(ratio.value)*t+j*.029;
        c.lineTo(480+417*Math.cos(a),420+360*Math.sin(2*t+.2));
      }
      c.lineWidth=1.5; c.strokeStyle=j<16?'#153d4ab3':'#dc5228ad'; c.stroke();
    }
  }
  ratio.onchange=plot; plot();
}
const form=document.querySelector('form');
if(form){
  function draft(){
    const d=Object.fromEntries(new FormData(form));
    return {title:'[Challenge] '+d.title,body:['## '+d.kind+' / '+d.field,d.statement,'## Acceptance criteria',d.criteria,'## Prior work',d.progress,d.url,d.goal?'~~~text\n'+d.goal+'\n~~~':''].join('\n\n')};
  }
  form.onsubmit=e=>{
    e.preventDefault();
    location.href='https://github.com/PAMF2/kinetheorix/issues/new?'+new URLSearchParams(draft());
  };
  document.querySelector('#download').onclick=()=>{
    const d=draft(), a=document.createElement('a');
    a.href=URL.createObjectURL(new Blob([d.title+'\n\n'+d.body],{type:'text/plain'}));
    a.download='challenge.md'; a.click(); setTimeout(()=>URL.revokeObjectURL(a.href),1000);
  };
}
