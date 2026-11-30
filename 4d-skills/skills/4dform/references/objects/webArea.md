---
object: "webArea"
json_type: "webArea"
keywords: ["web area", "webArea", "WA OPEN URL", "WA Evaluate JavaScript", "$4d", "FileMaker.PerformScript", "embedded engine", "urlSource"]
summary: "Web area object: URL loading (protocol prefixes, silent HFS failure), form events that may not fire, the $4d JavaScript bridge (embedded engine only, asynchronous), and the WA command signatures."
---

# 4D Web Area Object

Reference: https://developer.4d.com/docs/FormObjects/webArea

## Basic Definition

```json
{
	"chartArea": {
		"type": "webArea",
		"top": 48,
		"left": 0,
		"width": 720,
		"height": 462,
		"webEngine": "embedded",
		"methodsAccessibility": "all",
		"events": ["onEndUrlLoading", "onUrlLoadingError"]
	}
}
```

`webEngine` is `"embedded"` or `"system"`; `methodsAccessibility` is
`"none"` or `"all"`. `urlSource` (a variable whose value is loaded as a
URL) is optional — loading by `WA OPEN URL` works without it, and
assigning both mechanisms can load the page twice.

## Loading a URL: the protocol prefix is not optional on macOS

`WA OPEN URL` needs a URL, not a bare path. On macOS a path without a
protocol **fails silently**: the area stays black/blank, no
`onUrlLoadingError`, no event, nothing in the trace. In particular
`File($path).platformPath` is an HFS path (`Macintosh HD:private:var:…`)
and does not load. The working form for a POSIX path (which already
starts with `/`) is:

```4d
WA OPEN URL(*; "chartArea"; "file://"+$posixPath)
```

`"file:///"+$posixPath` is malformed (four slashes). The docs say HFS
paths are accepted; measured on 21.2 LTS (macOS, build 100711) they are
not — treat the protocol prefix as mandatory and verify with a window
capture, not with the absence of an error.

Related traps on the same boundary:

* `File($urlString)` with a `file://` string throws
  `[3] A valid posix path was expected` — keep paths and URLs as
  separate variables.
* `4D.File` has no `.url` property (reading it returns Undefined).
* `WA SET PAGE CONTENT` must never follow `WA OPEN URL` (it destroys the
  page's JavaScript context; see the 4daikit skill for the streaming
  variant of this rule).
* A page on a non-displayed form page never loads: `WA OPEN URL` has no
  effect for an area that is not on the displayed page.

## Form events may not fire

`onBeginUrlLoading` / `onEndUrlLoading` / `onUrlLoadingError` did not
fire at all on 21.2 LTS (macOS, build 100711) — for local `file://`
pages *and* for `https://` pages, with both engines, while the page
visibly loaded. Do not build logic that depends on them (e.g. injecting
a script "after the page finished loading"). Inject what the page needs
at page-build time instead: e.g. for a page that calls
`FileMaker.PerformScript(...)` (a FileMaker web-viewer API), insert a
shim `<script>` before `</head>` while assembling the HTML — the stored
template stays byte-identical and no timing is involved:

```js
window.FileMaker={PerformScript:function(name,param){
  $4d.wv_save(param,'<patientID>','<staffName>',function(){})}};
```

## The `$4d` bridge

With `"webEngine": "embedded"` **and** `"methodsAccessibility": "all"`,
the page gets the `$4d` object and can call project methods:

```js
$4d.myMethod(param1, param2, function(result){ /* return value */ });
```

* Under `"webEngine": "system"` the `$4d` object does not exist
  (`typeof $4d` → `undefined`) — method calls from the page throw and,
  if the page wraps them in `try/catch`, fail invisibly.
* The callback must be the **last** argument; it receives the method's
  return value.
* Calls are **asynchronous**: the 4D method runs when the form process
  next gets control. Code that queries the database in the same event
  tick right after triggering a save sees no record — verify on a later
  event (timer, callback).
* Errors inside the 4D method surface in the callback's result/status,
  not as JS exceptions.

## Command signatures (easy to mix up)

```4d
// returns the value; the type constant is the LAST parameter
$result:=WA Evaluate JavaScript(*; "chartArea"; "typeof $4d"; Is text)

// takes a function NAME plus a result VARIABLE, then the parameters
WA EXECUTE JAVASCRIPT FUNCTION(*; "chartArea"; "save"; $result)
```

`WA Evaluate JavaScript` with a 5th "result" parameter is a runtime
error (alert; hangs a CLI run). Wrap page calls in
`try{...}catch(e){...}` inside the JavaScript when you need the error
text back.

## Capturing a web area

`FORM SCREENSHOT` renders the form offscreen and cannot capture web area
content — the area comes out black even though the on-screen window
shows the page (and the offscreen render drives no load events either).
Capture the real window with macOS `screencapture` instead — see
`skills/4dcli/SKILL.md`, "Web areas are invisible to FORM SCREENSHOT".
