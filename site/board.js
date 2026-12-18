const $ = selector => document.querySelector(selector);
const repo = 'https://github.com/PAMF2/kinetheorix/';
const link = path => repo+'blob/main/'+path;
function add(parent, tag, text, href) {
  const node = document.createElement(tag);
  node.textContent=text;
  if(href) node.href=href;
  parent.append(node);
  return node;
}
const track=$('#track'), field=$('#field'), statusFilter=$('#status'), search=$('input');
for (const name of [...new Set(catalog.map(c=>c.field))].sort()) add(field,'option',name);
function list(){
  const cards=$('#cards'); cards.replaceChildren();
  const matches=catalog.filter(c=>(!track.value||track.value===c.kind)&&(!field.value||field.value===c.field)&&
    (!statusFilter.value||statusFilter.value===c.status)&&
    [c.title,c.description,c.field,c.id,c.author].join(' ').toLowerCase().includes(search.value.trim().toLowerCase()));
  $('#count').textContent=matches.length+' of '+catalog.length+' challenges';
  if(!matches.length) add(cards,'p','No matches. Try a broader search or clear a filter.');
  for(const c of matches){
    const item=add(cards,'a','','#'+c.id);
    add(item,'small',c.field+' / '+c.kind);
    add(item,'h3',c.title);
    add(item,'p',c.description);
    add(item,'strong',c.status+'  ↗');
  }
}
function route(){
  const c=catalog.find(card=>card.id===location.hash.slice(1)), detail=$('#detail');
  $('#board').hidden=!!c; $('.heading').hidden=!!c; detail.hidden=!c;
  detail.replaceChildren();
  document.title=(c?c.title:'Challenges')+' · Kinetheorix';
  if(c){
    add(detail,'a','← All challenges','challenges.html#all');
    add(detail,'small',c.field+' / '+c.kind+' / '+c.status);
    add(detail,'h1',c.title); add(detail,'p',c.description);
    if(c.kind==='Practice'){
      add(detail,'p','Proposed by '+c.author+' · Fixed statement');
      add(detail,'pre',c.source);
      add(detail,'h2','Submit a proof');
      const id=c.path.includes('/community/')?c.path:c.id;
      add(detail,'p','Write proof steps in my.phy. You may use have and use. End with finish by followed by an allowed tactic. Try the shortest solution first.');
      add(detail,'pre','finish by grind');
      add(detail,'pre','cargo run -- challenge '+id+' my.phy');
      add(detail,'a','Read the submission guide →','solutions.html');
      add(detail,'h2','Reviewed solutions');
      if(!c.solutions.length) add(detail,'p','No solution in this repository yet. This is a practice exercise.');
      for(const s of c.solutions) add(detail,'a',s.split('/').pop()+' ↗',link(s));
      add(detail,'p',''); add(detail,'a','Inspect the goal ↗',link(c.path));
    }else{
      add(detail,'h2','What would count?'); add(detail,'p',c.criteria);
      if(c.id==='fput'){
        add(detail,'h2','A four-site calculation');
        add(detail,'p','The nonlinear chain can conserve energy while the sum of its bond currents changes. Inspect the exact derivative and compare the initial slope with a simulation.');
        add(detail,'a','Read the derivation and run the proof', 'transport.html');
        add(detail,'pre','cargo run -- prove examples/fput_current.phy');
      }
      if(['mass-gap','flow','spin-two'].includes(c.id)){
        add(detail,'a','Inspect the Lean definitions ↗',link('PhysicsLib/Frontiers.lean'));
        add(detail,'pre','lake build PhysicsLib\nlake env lean PhysicsLib/Frontiers.lean');
        add(detail,'p','Building the file checks definitions and auxiliary lemmas. It does not settle the research question.');
      }
      if(c.id==='hubble') add(detail,'pre','cargo run -- experiment challenges/hubble.phy challenges/hubble.csv');
      add(detail,'h2','Sources');
      for(const [name,url] of c.links) add(add(detail,'p',''),'a',name+' ↗',url);
    }
    add(detail,'h2','Contribute');
    add(detail,'a','Discuss on GitHub ↗',repo+'issues/new?'+new URLSearchParams({title:'['+c.id+'] '+c.title}));
    add(detail,'p',''); add(detail,'a','Submit a solution via pull request ↗',repo+'compare');
    copies(detail);
  }
  window.scrollTo(0,0);
}
for(const input of [search,track,field,statusFilter]) input.addEventListener('input',list);
window.addEventListener('hashchange',route);
list(); route();
