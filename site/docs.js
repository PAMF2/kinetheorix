const $ = selector => document.querySelector(selector);
const legacy = {
  'learn.html#install': 'install.html',
  'learn.html#spring': 'quickstart.html',
  'learn.html#lemma': 'theorems.html',
  'learn.html#contribute': 'solutions.html',
  'ai.html#data': 'experiments.html#generate-a-model-from-csv'
};
const old = location.pathname.split('/').pop() + location.hash;
if (Object.hasOwn(legacy, old)) location.replace(legacy[old]);

const dark = matchMedia('(prefers-color-scheme: dark)').matches;
let chosen = null;
try { chosen = localStorage.getItem('docs-theme'); } catch {}
function theme(enabled) {
  document.documentElement.classList.toggle('dark', enabled);
  $('#theme').setAttribute('aria-pressed', String(enabled));
}
theme(chosen ? chosen === 'dark' : dark);
$('#theme').onclick = () => {
  theme(!document.documentElement.classList.contains('dark'));
  try { localStorage.setItem('docs-theme', $('.dark') ? 'dark' : 'light'); } catch {}
};

const topics = $('#topics');
function menu(open) {
  topics.classList.toggle('open', open);
  $('#menu').setAttribute('aria-expanded', String(open));
  if (open) topics.querySelector('[aria-current]').scrollIntoView({block:'nearest'});
}
$('#menu').onclick = () => menu(!topics.classList.contains('open'));
topics.onclick = () => menu(false);
const selected = topics.querySelector('[aria-current]');
if (selected.offsetTop > topics.clientHeight - 60) topics.scrollTop = selected.offsetTop - 100;

const dialog = $('dialog');
const input = dialog.querySelector('input');
const results = $('#results');
function search() {
  const query = input.value.toLowerCase().trim();
  const terms = query.split(/\s+/);
  const found = sections.map(([title, name, url, body]) => {
    const head = (title + ' ' + name).toLowerCase();
    const text = head + ' ' + body.toLowerCase();
    if (!terms.every(term => text.includes(term))) return null;
    const score = Number(head.includes(query)) * 5 + terms.filter(t => head.includes(t)).length;
    return {title,name,url,body,score};
  }).filter(Boolean).sort((a,b) => b.score - a.score);
  results.replaceChildren();
  for (const item of found.slice(0, 14)) {
    const a = document.createElement('a');
    a.href = item.url;
    a.textContent = item.title + '  /  ' + item.name;
    const preview = document.createElement('small');
    const start = Math.max(0, item.body.toLowerCase().indexOf(terms[0]) - 28);
    preview.textContent = (start ? '…' : '') + item.body.slice(start,start+108) + '…';
    a.append(preview);
    a.onclick = () => dialog.close();
    results.append(a);
  }
  if (!found.length) results.textContent = 'No matching section. Try a command such as derive or simulate.';
}
function openSearch() {
  menu(false);
  input.value = '';
  search();
  dialog.showModal();
  input.focus();
}
$('#search').onclick = openSearch;
$('#close').onclick = () => dialog.close();
input.oninput = search;
document.addEventListener('keydown', e => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
    e.preventDefault();
    openSearch();
  }
  if (e.key === 'Escape') menu(false);
  if (!dialog.open) return;
  if (e.key === 'Enter' && e.target === input) results.firstElementChild?.click();
  if (['ArrowDown','ArrowUp'].includes(e.key)) {
    e.preventDefault();
    const items = [input,...results.querySelectorAll('a')];
    const next = items.indexOf(e.target) + (e.key === 'ArrowDown' ? 1 : -1);
    items[(next + items.length) % items.length].focus();
  }
});

const heads = [...document.querySelectorAll('main h2')];
const outline = [...document.querySelectorAll('.outline a[href^="#"]')];
for (const h of heads) {
  const link = document.createElement('a');
  link.href = '#' + h.id;
  link.setAttribute('aria-label','Link to ' + h.textContent);
  link.textContent = '#';
  h.append(link);
}
function highlight() {
  const current = heads.filter(h => h.getBoundingClientRect().top < 165).pop() || heads[0];
  for (const a of outline) a.classList.toggle('current', a.hash === '#' + current?.id);
}
document.addEventListener('scroll', highlight, {passive:true});
highlight();

for (const code of document.querySelectorAll('pre code')) {
  const source = code.textContent.trimEnd();
  const lang = code.className.replace('language-', '');
  const bar = document.createElement('div');
  bar.className = 'bar';
  bar.textContent = ({phy:'Kinetheorix',sh:'Terminal',txt:'Scenario',text:'Output',csv:'CSV',json:'JSON'})[lang] || lang;
  const button = document.createElement('button');
  button.textContent = 'Copy';
  button.onclick = async () => {
    try {
      await navigator.clipboard.writeText(source);
      button.textContent = 'Copied';
    } catch {
      const range = document.createRange();
      range.selectNodeContents(code);
      getSelection().removeAllRanges();
      getSelection().addRange(range);
      button.textContent = 'Selected';
    }
    setTimeout(() => button.textContent='Copy',1500);
  };
  bar.append(button);
  code.before(bar);
  if (['phy','txt','sh'].includes(lang)) {
    code.replaceChildren();
    const tokens = /(#.*|\b(?:rate|state|symbol|conserve|input|positive|count|let|print|measure|reference|assume|theorem|goal|prove|have|use|end|finish|by|step|steps|set|lagrangian|symmetry|import|cargo|lake|python|vector2|tensor2|wave_ring)\b|\b\d+(?:\.\d+)?\b)/g;
    source.split(tokens).forEach((token,i) => {
      if (i % 2 === 0) return code.append(token);
      const span = document.createElement('span');
      span.className = token.startsWith('#') ? 'comment' : /^\d/.test(token) ? 'num' : 'kw';
      span.textContent = token;
      code.append(span);
    });
  }
}
