//%attributes = {}
// Example control case: the same search through the classic language.
#DECLARE()->$count : Integer
QUERY([Sample]; [Sample]value>7)
$count:=Records in selection([Sample])
REDUCE SELECTION([Sample]; 0)
