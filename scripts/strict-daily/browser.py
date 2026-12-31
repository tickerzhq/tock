"""Exercise the browser adapter with locally routed fixtures, no server or external requests."""
import os
from pathlib import Path
import shutil
import subprocess
from urllib.parse import urlparse
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[2]
files = {name:(root / name).read_bytes() for name in (
    'site/fixtures/lean/perm.tock','site/fixtures/lean/perm.csv','site/public/tock.wasm',
    'site/src/wasm/tock_wasm.js','lean/DailyRows.lean','replays/perm.lean',
    'scripts/strict-daily/strict.mjs','scripts/strict-daily/vectors.mjs')}
files['bindings'] = subprocess.check_output([
    os.getenv('TOCK_BIN','tock'),'rule',str(root/'site/fixtures/lean/perm.tock'),
    '--emit','bindings']).rstrip(b'\n')
files[''] = b'<!doctype html><title>Strict daily</title>'

def fixture(route):
    name = urlparse(route.request.url).path[1:]
    if name not in files or not route.request.url.startswith('https://tock.test/'):
        return route.abort()
    mime = 'text/javascript' if name.endswith(('.js','.mjs')) else 'text/html' if not name else 'application/octet-stream'
    route.fulfill(status=200,body=files[name],content_type=mime)

with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=shutil.which('chromium'),headless=True)
    page = browser.new_page()
    page.route('**/*',fixture)
    page.goto('https://tock.test/')
    passed = page.evaluate("""async () => {
        const {initSync,lean_replay}=await import('/site/src/wasm/tock_wasm.js')
        const {strictDaily,wasmEngine}=await import('/scripts/strict-daily/strict.mjs')
        const {vectors}=await import('/scripts/strict-daily/vectors.mjs')
        const bytes=async p=>new Uint8Array(await (await fetch(p)).arrayBuffer())
        const text=async p=>(await fetch(p)).text()
        initSync({module:await bytes('/site/public/tock.wasm')})
        const model=await text('/lean/DailyRows.lean'), bindings=await text('/bindings')
        return vectors(await bytes('/site/fixtures/lean/perm.tock'),await bytes('/site/fixtures/lean/perm.csv'),
            await text('/replays/perm.lean'), opts=>strictDaily({...opts,model,bindings},wasmEngine(lean_replay)))
    }""")
    print('Headless Chromium',browser.version,len(passed),'checks passed')
    browser.close()
