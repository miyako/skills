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
		"methodsAccessibility": "none",
		"events": ["onEndUrlLoading", "onUrlLoadingError"]
	}
}
```

`webEngine` is `"embedded"` or `"system"`; `methodsAccessibility` is
`"none"` or `"all"`. `urlSource` (a variable whose value is loaded as a
URL) is optional — loading by `WA OPEN URL` works without it, and
assigning both mechanisms can load the page twice.

Setting `"all"` exposes accessible project methods to page scripts.
Use `"none"` unless the bridge is required; only expose reviewed methods
to content and origins you trust, and validate and authorize every request
server-side. A local file or network location is not an authorization boundary.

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
`skills/4dcli/SKILL.md`, "Web areas: capturing them".

## Post-save feedback: chain a second `$4d` call and close the dialog from it

A web-area "save" that only calls one `$4d` method and discards the
callback result is **silent**: the record commits, the window stays open,
and the user concludes the button does nothing. The embedded engine does
not display JavaScript `alert()` either, so a swallowed failure looks
exactly like a silent success. The working pattern:

```js
// shim injected at page-build time (before </head>)
window.FileMaker = { PerformScript: function (name, param) {
    $4d.wv_save(param, 'P001', 'Staff', function (r) { $4d.wv_saved(r) });
} };
```

A **second** `$4d` call from inside the first call's JS callback works —
the callback runs after the first method returned, in the form's process.
`wv_saved` then does the post-save work where the form lives:

```4d
// wv_saved($ok : Object) -- runs in the form's process
#DECLARE($ok : Object)
If ($ok.success)
	RefreshOpenLists  // CALL FORM($listWindow; Formula(LoadResults("")))
	ACCEPT            // closes the DIALOG(...; *) form like an accept button
Else
	ALERT(Localized string("Alert_SaveFailed")+String($ok.error))
End if
```

`ACCEPT` executed from a `$4d`-invoked method closes the non-blocking
`DIALOG(form; data; *)` form exactly like an accept button would, and
same-process `CALL FORM($window; Formula(...))` refreshes another open
form of that process (the formula runs in the target window's form
context).

## When WA commands work: after the first display, from the form's context

* **`WA OPEN URL` during `On Load` has no effect.** The area is not yet
  displayed; the call returns without error and the area stays white for
  the life of the form (assigning the `urlSource` variable in `On Load`
  does not work either). Measured on 21.2 LTS with both engines.
* **WA commands run from plain method code after `DIALOG(form; data; *)`
  no-op or hang** (`WA Evaluate JavaScript` returns empty, the process
  idles), even with the window activated first. See also
  `skills/4dlang/references/pitfalls.md`, "Web areas".

Both have the same fix: issue the call from the form's own event context,
after the first display cycle. Either set a timer in `On Load` and load or
evaluate in `On Timer`:

```4d
// form method
Case of
	: (FORM Event.code=On Load)
		SET TIMER(1)
	: (FORM Event.code=On Timer)
		SET TIMER(0)
		WA OPEN URL(*; "chartArea"; Form.url)
End case
```

(declare `"onTimer"` in the form's `events` array, or the timer silently
never fires), or queue the call from the opener with `CALL FORM`, which
also runs it in the form's context:

```4d
DIALOG("Answer"; $params; *)
CALL FORM($window; Formula(AnswerLoadPage); *)  // AnswerLoadPage: WA OPEN URL(*; "webArea"; $url)
```

Either way the process hosting the dialog must idle in its event loop: the
method that opened the dialog must **end**. While it runs (`DELAY PROCESS`,
a polling loop), timers, `CALL FORM` tasks and queued `$4d` callbacks do
not execute (`skills/4dstartup/SKILL.md`). Verified by window capture: the
same form that stays blank with the `On Load` load renders fully with a
deferred one.
