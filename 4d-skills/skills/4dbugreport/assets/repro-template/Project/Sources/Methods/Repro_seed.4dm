//%attributes = {}
// Seeds the data the cases need, once per data file. Keep it deterministic.
var $i : Integer
var $e : 4D.Entity
If (ds.Sample.all().length=0)
	For ($i; 1; 10)
		$e:=ds.Sample.new()
		$e.value:=$i
		$e.save()
	End for
End if
