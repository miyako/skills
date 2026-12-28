//%attributes = {}
// Minimal reproduction harness.
//
// Each case is {name; expected; run}: run is a Formula returning the actual
// value; the case is "ok" when String(actual) = String(expected). Add one case
// per variant, and a control case for every suspected cause (the same query
// without the index, without the relation, through another entry point...).
//
// Output: the 4D version and build, then a tab-separated table and a count of
// wrong cases, between REPRO-BEGIN and REPRO-END on standard output and in
// repro-results.tsv next to the project folder.
// Headless: 4D --headless --project=<...>/Repro.4DProject --data=<dir>/data.4DD
//           --create-data --startup-method=Repro --user-param=quit
// From the GUI, run the method Repro: it does not quit.

var $cases : Collection
var $case : Object
var $actual; $report; $param; $version : Text
var $build; $wrong; $ignored : Integer
var $ok : Boolean

Repro_seed

$cases:=[]
// Replace with the cases of the report. Keep each one a single statement.
$cases.push({name: "ORDA query, value > 7"; expected: 3; run: Formula(ds.Sample.query("value > :1"; 7).length)})
$cases.push({name: "QUERY, value > 7 (control: classic language)"; expected: 3; run: Formula(Repro_classic_count)})

$version:=Application version($build; *)
$report:="4D "+$version+" ("+Application version+") build "+String($build)+"\n"
$report+="Application type "+String(Application type)+", "+(Is compiled mode ? "compiled" : "interpreted")+"\n"
$report+="result\tcase\texpected\tactual\n"
For each ($case; $cases)
	Try
		$actual:=String($case.run.call())
	Catch
		$actual:="error "+JSON Stringify(Last errors)
	End try
	$ok:=($actual=String($case.expected))
	$wrong+=Num(Not($ok))
	$report+=($ok ? "ok" : "WRONG")+"\t"+$case.name+"\t"+String($case.expected)+"\t"+$actual+"\n"
End for each
$report+=String($wrong)+" wrong of "+String($cases.length)+"\n"

LOG EVENT(Into system standard outputs; "REPRO-BEGIN\n"+$report+"REPRO-END\n")
File("/PACKAGE/repro-results.tsv").setText($report)
$ignored:=Get database parameter(User param value; $param)
If ($param="quit")
	QUIT 4D
End if
