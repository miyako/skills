# Localising a page served by the project

Some demos open a companion HTML page in the browser (`OPEN URL` to the
project's web server, a component's `WebFolder/`). XLIFF does not reach
it. For a small static page, a JavaScript dictionary is enough and the
HTML stays untouched (verified on a 4D 21 R5 demo page with ~60 strings).

## Language from 4D

When the page must match the 4D window rather than the browser, pass the
UI language in the URL (whether a demo page follows 4D or the browser
language with its own selector is a decision: see
[`demo-localise` browser localisation](../../demo-localise/references/browser-localisation.md)):

```4d
// Assumes $url already has a query, no fragment, and no lang parameter.
$url+="&lang="+Get database localization(Current localization)
OPEN URL($url)
```

For other URLs, construct the query correctly and encode the parameter
value; preserve any existing fragment and avoid duplicate `lang` parameters.
The page falls back to `navigator.language` when `?lang=` is absent.

## Dictionary file

Load `page.i18n.js` before the page's own deferred script, so the document
body exists before the tree walk:

```html
<script defer src="./page.i18n.js"></script>
<script defer src="./page.js"></script>
```

```js
const LANG = (new URLSearchParams(location.search).get('lang') || navigator.language || 'en')
  .slice(0, 2).toLowerCase();

const I18N = {
  ja: {
    'Current Values': '現在の値',
    'Request {i} / {count}': 'リクエスト {i} / {count}',
  },
};

function t(text, vars = {}) {
  const dict = I18N[LANG] || {};
  const out = Object.prototype.hasOwnProperty.call(dict, text) ? dict[text] : text;
  return out.replace(/\{(\w+)\}/g, (m, k) => (k in vars ? vars[k] : m));
}

function translatePage() {
  if (!I18N[LANG]) return;
  document.documentElement.lang = LANG;
  document.title = t(document.title);
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT, {
    acceptNode(node) {
      return node.parentElement?.closest('script, style, textarea, code, pre, [contenteditable]')
        ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT;
    },
  });
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    const key = node.nodeValue.replace(/\s+/g, ' ').trim();
    if (key && I18N[LANG][key] !== undefined) {
      const lead = /^\s/.test(node.nodeValue) ? ' ' : '';
      const trail = /\s$/.test(node.nodeValue) ? ' ' : '';
      node.nodeValue = lead + I18N[LANG][key] + trail;
    }
  }
  document.querySelectorAll('[title], [aria-label]').forEach((el) => {
    ['title', 'aria-label'].forEach((a) => {
      if (el.hasAttribute(a)) el.setAttribute(a, t(el.getAttribute(a)));
    });
  });
}

translatePage();
```

## Rules

* Keys are the **exact English text** of the node, whitespace collapsed.
  The English page needs no dictionary.
* This example assumes a small static page with an English/Japanese language
  choice. Review the selected nodes and attributes: matching text elsewhere
  can be translated accidentally. Do not apply a document-wide walk to user
  content; scope it to an owned static container instead. Two-letter language
  selection does not distinguish regional or script variants.
* Strings built in script go through `t('... {name} ...', {name})`, with
  named placeholders, never concatenation.
* **Inputs inside a sentence** ("Generate [1000] bytes of data") are
  separate text nodes around the input. Translate the fragments so the
  sentence reads in the target order: "Generate" → 「生成サイズ：」,
  "bytes of data" → 「バイト」.
* Dates and times use the page language
  (`toLocaleTimeString(LANG, ...)`), not a hard-coded locale.
* Review source comments for the intended audience; change them only when
  that is within the requested scope, preserving their technical meaning.
* Check every page state (results, errors, bursts) in each language: the
  TreeWalker runs once, at load, and dynamic text relies on `t()`.

Pages with many strings or several pages: use a real i18n library and
keep one JSON per language next to the XLIFF table instead.
