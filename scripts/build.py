"""Build the Pages directory and a self-contained offline edition."""
from base64 import b64encode
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
WEB = ROOT / 'web'
DIST = ROOT / 'dist'
subprocess.run(['cargo', 'build', '--release', '--locked', '--target', 'wasm32-unknown-unknown'], cwd=ROOT, check=True)
DIST.mkdir(exist_ok=True)
for filename in ['index.html', 'app.css', 'icon.svg', 'inter.woff2', 'Inter-LICENSE.txt']:
    shutil.copyfile(WEB / filename, DIST / filename)
shutil.copyfile(ROOT / 'LICENSE', DIST / 'LICENSE.txt')
shutil.copyfile(ROOT / 'target/wasm32-unknown-unknown/release/paperecg.wasm', DIST / 'paperecg.wasm')
(DIST / '.nojekyll').touch()
js = "(() => {\n'use strict';\n" + '\n'.join((WEB / f'{name}.js').read_text() for name in ('interface','strip','plot','app')) + '\n})();'
(DIST / 'app.js').write_text(js)

def encode(name):
    return b64encode((DIST / name).read_bytes()).decode('ascii')

# The portable edition opens from file:// and has no network dependencies.
css = (DIST/'app.css').read_text().replace('url(inter.woff2)', 'url(data:font/woff2;base64,' + encode('inter.woff2') + ')')
js = js.replace("await (await fetch('paperecg.wasm')).arrayBuffer()", "Uint8Array.from(atob('" + encode('paperecg.wasm') + "'), c=>c.charCodeAt(0))")
html = (DIST/'index.html').read_text().replace('icon.svg','data:image/svg+xml;base64,'+encode('icon.svg'))
html = html.replace("script-src 'self'", "script-src 'unsafe-inline'").replace("connect-src 'self'", "connect-src 'none'")
html = html.replace('<link rel="stylesheet" href="app.css">', '<style>'+css+'</style>')
html = html.replace('<script src="app.js"></script>', '<script>'+js+'</script>')
html = html.replace('<a class="brand" href="./">','<a class="brand" href="#">')
licenses = (DIST/'Inter-LICENSE.txt').read_text()+'\n'+(DIST/'LICENSE.txt').read_text()
(DIST/'PaperECG-offline.html').write_text(html+'\n<!--\n'+licenses+'\n-->\n')
print('Built', DIST)
