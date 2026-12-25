import re
import shutil
import subprocess
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
REFERENCE = ROOT / "4d-skills/skills/4dlocalise/references/web-pages.md"


class WebLocalisationTests(unittest.TestCase):
    @unittest.skipUnless(shutil.which("node"), "Node.js is unavailable")
    def test_dictionary_translates_static_text_but_not_code_or_editable_content(self):
        source = REFERENCE.read_text(encoding="utf-8")
        script = re.search(r"```js\n(.*?)\n```", source, re.DOTALL).group(1)
        harness = r"""
const vm = require('vm');
const assert = require('assert');
const script = require('fs').readFileSync(0, 'utf8');
const tags = ['p', 'script', 'style', 'textarea', 'code', 'pre', '[contenteditable]'];
const nodes = tags.map(tag => ({
  nodeValue: 'Current Values',
  parentElement: {closest: () => tag === 'p' ? null : {tag}},
}));
const attr = {
  hasAttribute: a => a === 'title',
  getAttribute: () => 'Current Values',
  setAttribute: (a, v) => { attr.value = v; },
};
const filters = {SHOW_TEXT: 4, FILTER_ACCEPT: 1, FILTER_REJECT: 2};
const document = {
  body: {}, title: 'Current Values', documentElement: {},
  querySelectorAll: () => [attr],
  createTreeWalker: (root, what, filter) => {
    assert.equal(what, 4);
    const allowed = nodes.filter(n => filter.acceptNode(n) === filters.FILTER_ACCEPT);
    return {nextNode: () => allowed.shift() || null};
  },
};
vm.runInNewContext(script, {
  document, NodeFilter: filters, navigator: {language: 'ja-JP'},
  location: {search: ''}, URLSearchParams,
});
assert.equal(nodes[0].nodeValue, '現在の値');
for (const node of nodes.slice(1)) assert.equal(node.nodeValue, 'Current Values');
assert.equal(document.title, '現在の値');
assert.equal(attr.value, '現在の値');
assert.equal(document.documentElement.lang, 'ja');
"""
        subprocess.run(["node", "-e", harness], input=script, text=True, check=True)


if __name__ == "__main__":
    unittest.main()
