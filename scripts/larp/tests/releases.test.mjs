// Which releases get built, with made-up lists: node --test scripts/larp/tests
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import test from 'node:test'

const folder = fileURLToPath(new URL('..', import.meta.url))
const python = process.platform === 'win32' ? 'python' : 'python3'
const release = (tag, day, prerelease = false, assets = ['zip.001', 'zip.002', 'SHA256SUMS.txt']) =>
  ({ tag_name: tag, prerelease, published_at: `2026-12-${day}T08:00:00Z`, assets: assets.map(a => ({ name: `LarpMoreBetter-${tag.slice(1)}.${a}`, browser_download_url: 'https://x/' + a })) })
function choose(releases, { tag = '', rebuild = false, published = [] } = {}) {
  const code = `import sys,json;sys.path.insert(0,sys.argv[1]);import releases as r;a=json.loads(sys.stdin.read());print(json.dumps(r.choose(*a)))`
  return JSON.parse(execFileSync(python, ['-c', code, folder], { input: JSON.stringify([releases, tag, rebuild, published]), stdio: ['pipe', 'pipe', 'ignore'] }))
}
const list = [release('v0.8.1', 18), release('v0.9.0', 21), release('v0.8.1-hotfix2', 16, true)]

test('builds what is missing from v0.9.0 on, and nothing twice', () => {
  assert.deepEqual(choose(list), [['v0.9.0'], 'v0.9.0'])
  assert.deepEqual(choose(list, { published: ['v0.9.0', 'v0.9.2'] })[0], ['v0.9.0'], "Amer on VODKA's v0.9.0 is another release")
  assert.deepEqual(choose(list, { published: ['larp-v0.9.0'] })[0], [])
  assert.deepEqual(choose([...list, release('v0.10.0', 28), release('v0.9.1', 24)])[0], ['v0.9.0', 'v0.9.1', 'v0.10.0'])
})
test('takes a newer hotfix, never an older one or a half-uploaded release', () => {
  assert.deepEqual(choose([...list, release('v0.9.0-hotfix1', 23, true)])[0], ['v0.9.0', 'v0.9.0-hotfix1'])
  assert.deepEqual(choose([...list, release('v0.8.2-hotfix1', 23, true)])[0], ['v0.9.0'])
  assert.deepEqual(choose([...list, release('v0.9.2', 24, false, ['zip.001', 'zip.003', 'SHA256SUMS.txt'])])[0], ['v0.9.0'])
  assert.deepEqual(choose([...list, release('v0.9.2', 24, false, ['zip'])])[0], ['v0.9.0'])
})
const run = (code, input) => JSON.parse(execFileSync(python, ['-c', `import sys,json;sys.path.insert(0,sys.argv[1]);import releases as r;a=json.loads(sys.stdin.read());${code}`, folder],
  { input: JSON.stringify(input), encoding: 'utf8', stdio: ['pipe', 'pipe', 'ignore'] }))
test('reads both places: a release that only one of them has, or has whole, counts', () => {
  const both = (own, github) => run(`
def read(host):
    found = a[0 if 'gtahub' in host else 1]
    if found is None: raise OSError('down')
    return found
r.read_releases = read
print(json.dumps(r.choose(r.everywhere(), '', False, ['larp-v0.8.1'])))`, [own, github])
  const named = release('v0.9.0', 26, false, ['x'])
  named.assets = ['LarpMoreBetter-0.9.0-Moonshot.zip', 'SHA256SUMS.txt'].map(name => ({ name, browser_download_url: 'https://x/' + name }))
  const list = [release('v0.8.1', 21)]
  assert.deepEqual(both([...list, named], [named, release('v0.9.1', 27, false, ['zip', 'SHA256SUMS.txt'])]), [['v0.9.0', 'v0.9.1'], 'v0.9.1'])
  assert.deepEqual(both([...list, release('v0.9.0', 26, false, ['zip'])], [named])[0], ['v0.9.0'], 'half there, whole on GitHub')
  assert.deepEqual(both(null, [named])[0], ['v0.9.0'])
  assert.throws(() => both(null, null))
})
test('takes a tag the way people type it', () => {
  const typed = ['v0.9.0 — Moonshot', 'Larp More Better v0.9.1', '0.9.1', ' larp-v0.8.1 ', 'v0.8.1-hotfix1', 'abc', '']
  assert.deepEqual(run('print(json.dumps([r.typed(x) for x in a]))', typed), ['v0.9.0', 'v0.9.1', 'v0.9.1', 'v0.8.1', 'v0.8.1-hotfix1', 'abc', ''])
})
test('rebuilds only the newest stable release, or the one that is named', () => {
  assert.deepEqual(choose(list, { tag: 'v0.9.0', rebuild: true, published: ['larp-v0.9.0'] })[0], ['v0.9.0'])
  assert.deepEqual(choose(list, { rebuild: true, published: ['larp-v0.9.0'] })[0], ['v0.9.0'])
  assert.throws(() => choose(list, { tag: 'v9.9.9' }))
  assert.throws(() => choose(list, { tag: 'v0.8.1' }), 'from before the launcher that is here')
})
