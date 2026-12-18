from playwright.sync_api import sync_playwright
from pathlib import Path
from http.server import ThreadingHTTPServer,SimpleHTTPRequestHandler
from threading import Thread
import os
Path('target').mkdir(exist_ok=True)
os.chdir('site')
class Quiet(SimpleHTTPRequestHandler):
 def log_message(self,*a): pass
http=ThreadingHTTPServer(('127.0.0.1',0),Quiet)
Thread(target=http.serve_forever,daemon=True).start()
url=f'http://127.0.0.1:{http.server_port}/'
with sync_playwright() as p:
 browser=p.chromium.launch()
 page=browser.new_page()
 errors=[]
 page.on('pageerror',lambda e: errors.append(str(e)))
 for w in [1330,375]:
  page.set_viewport_size(dict(width=w,height=850))
  for f in Path('.').glob('*.html'):
   page.goto(url+f.name)
   assert page.evaluate("document.documentElement.scrollWidth<=innerWidth"),(w,f)
   if w==1330:
    for href in page.locator('a[href]').evaluate_all('(items) => items.map(a => a.getAttribute("href"))'):
     if href.startswith(('https:', 'http:')): continue
     path,_,fragment=href.partition('#')
     dest=Path(path) if path else f
     assert dest.is_file(),(f,href)
     if fragment and dest.name!='challenges.html':
      assert f'id="{fragment}"' in dest.read_text(encoding='utf8'),(f,href)
   if f.name=='index.html':
    page.screenshot(path=f'../target/site{w}.png')
    page.select_option('#ratio','5')
  page.goto(url+'learn.html')
  page.keyboard.press('Control+k')
  page.fill('dialog input','broken symmetry')
  page.keyboard.press('Enter')
  page.wait_for_url('**/troubleshooting.html#broken-symmetry')
  page.click('#theme')
  page.reload()
  assert page.locator('html.dark').count()==1
  page.click('#theme')
  if w<800:
   page.click('#menu')
  page.click('#topics a[href="quickstart.html"]')
  page.wait_for_selector('pre .bar button')
  assert page.locator('main h2').count()==4
  page.goto(url+'challenges.html')
  assert page.locator('#cards a').count()>=14
  page.select_option('#track','Theory')
  assert page.locator('#cards a').count()>=6
  page.click('a[href="#fput"]')
  page.click('#detail a[href="transport.html"]')
  page.wait_for_selector('#verify-the-derivative')
  assert page.locator('pre code').filter(has_text='balance -mass').count()==1
  page.goto(url+'challenges.html')
  page.fill('input','spin-2 chain')
  assert page.locator('#cards a').count()==1
  page.click('#cards a')
  page.wait_for_selector('#detail h1')
  page.click('#detail a:first-child')
  page.wait_for_selector('#board')
  page.goto(url+'challenges.html#collision')
  page.wait_for_selector('#detail pre')
  assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
 page.goto(url+'submit.html')
 for e in page.locator('form input,form textarea').all():
  e.fill('https://example.org' if e.get_attribute('name')=='url' else 'Test & review')
 page.route('https://github.com/**',lambda r:r.fulfill(status=200,body='mock'))
 page.click('form button:first-of-type')
 page.wait_for_url('https://github.com/**')
 assert 'Test+%26+review' in page.url
 assert not errors,errors
 print('Passed desktop and mobile site tests, GitHub request intercepted')
 browser.close()
http.shutdown()
