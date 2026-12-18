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
   if f.name=='index.html':
    page.screenshot(path=f'../target/site{w}.png')
    page.select_option('#ratio','5')
  page.goto(url+'challenges.html')
  assert page.locator('#cards a').count()>=11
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
