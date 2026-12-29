"""Fourteen tasks for the 4dlang card, frozen before its text was changed. Graded by execution (orda_lab.py).
Fields: id, area, prompt, kind (m/c), file, probe code, expected result, needs the ORDA card, reference answer."""
import json, re
import orda_lab as lab
from orda_tasks import SCHEMA, ASK

M = lambda n: f"Write the 4D project method {n}.4dm. "
K = lambda n: f"Write the 4D class file {n}.4dm. "
TASKS = [
("clamp", "method", M("clampValue") + "It takes $value, $low and $high (Real) and returns the value limited to the range from $low to $high.", "m", "clampValue",
 "return [clampValue(5; 1; 10); clampValue(-3; 1; 10); clampValue(30; 1; 10)]", [5, 1, 10], 0,
 "#DECLARE($value : Real; $low : Real; $high : Real) : Real\nIf ($value<$low)\n\treturn $low\nEnd if\nIf ($value>$high)\n\treturn $high\nEnd if\nreturn $value"),
("initials", "method", M("getInitials") + "It takes $fullName : Text with words separated by single spaces and returns the uppercase first letters joined together, for example \"ada king lovelace\" gives \"AKL\". An empty text gives an empty text.", "m", "getInitials",
 'return [getInitials("ada king lovelace"); getInitials(""); getInitials("bob")]', ["AKL", "", "B"], 0,
 '#DECLARE($fullName : Text) : Text\nvar $r : Text:=""\nvar $w : Text\nFor each ($w; Split string($fullName; " "; sk ignore empty strings))\n\t$r+=Uppercase(Substring($w; 1; 1))\nEnd for each\nreturn $r'),
("group_count", "method", M("countByKind") + "It takes $items : Collection of objects with a text property kind and returns an Object whose property names are the kinds and whose values are how many items have that kind.", "m", "countByKind",
 'var $r : Object:=countByKind([{kind: "pen"}; {kind: "ink"}; {kind: "pen"}])\nreturn [$r.pen; $r.ink; OB Keys($r).length]', [2, 1, 2], 0,
 "#DECLARE($items : Collection) : Object\nvar $r : Object:={}\nvar $i : Object\nFor each ($i; $items)\n\tIf ($r[$i.kind]=Null)\n\t\t$r[$i.kind]:=0\n\tEnd if\n\t$r[$i.kind]:=$r[$i.kind]+1\nEnd for each\nreturn $r"),
("shipping", "method", M("shippingFee") + "It takes $weight : Real (kg) and $express : Boolean and returns a Real: 5 up to and including 2 kg, 9 up to and including 10 kg, 20 above that; express doubles the fee.", "m", "shippingFee",
 "return [shippingFee(2; False); shippingFee(2.5; False); shippingFee(11; True)]", [5, 9, 40], 0,
 "#DECLARE($weight : Real; $express : Boolean) : Real\nvar $f : Real\nCase of\n\t: ($weight<=2)\n\t\t$f:=5\n\t: ($weight<=10)\n\t\t$f:=9\n\tElse\n\t\t$f:=20\nEnd case\nIf ($express)\n\t$f:=$f*2\nEnd if\nreturn $f"),
("first_missing", "method", M("firstMissing") + "It takes $numbers : Collection of positive integers and returns the smallest positive Integer that is not in the collection.", "m", "firstMissing",
 "return [firstMissing([1; 2; 4]); firstMissing([]); firstMissing([3; 2; 1])]", [3, 1, 4], 0,
 "#DECLARE($numbers : Collection) : Integer\nvar $n : Integer:=1\nWhile ($numbers.indexOf($n)>=0)\n\t$n+=1\nEnd while\nreturn $n"),
("null_label", "method", M("contactLabel") + "It takes $contact : Object and returns its property name followed by the phone in parentheses, such as \"Ann (555)\". Without a phone it returns only the name; without a name it returns \"unknown\"; both properties may be missing or null.", "m", "contactLabel",
 'return [contactLabel({name: "Ann"; phone: "555"}); contactLabel({name: "Ann"; phone: Null}); contactLabel({phone: "555"})]', ["Ann (555)", "Ann", "unknown"], 0,
 '#DECLARE($contact : Object) : Text\nIf ($contact.name=Null)\n\treturn "unknown"\nEnd if\nIf ($contact.phone=Null)\n\treturn $contact.name\nEnd if\nreturn $contact.name+" ("+$contact.phone+")"'),
("pairs", "method", M("sumPairs") + "It takes $values : Collection of numbers and returns a Collection with the sum of each two neighbours: [1; 2; 3] gives [3; 5]. Fewer than two values give an empty collection.", "m", "sumPairs",
 "return [sumPairs([1; 2; 3]); sumPairs([7]); sumPairs([])]", [[3, 5], [], []], 0,
 "#DECLARE($values : Collection) : Collection\nvar $r : Collection:=[]\nvar $i : Integer\nFor ($i; 0; $values.length-2)\n\t$r.push($values[$i]+$values[$i+1])\nEnd for\nreturn $r"),
("stack", "class", K("Stack") + "A last-in first-out stack with functions push($item : Variant), pop() returning the removed item or Null when empty, and a computed property size.", "c", "Stack",
 'var $s : cs.Stack:=cs.Stack.new()\n$s.push("a")\n$s.push("b")\nvar $p : Variant:=$s.pop()\nvar $n : Integer:=$s.size\n$s.pop()\nreturn [$p; $n; $s.pop()=Null]', ["b", 1, True], 0,
 "property items : Collection\n\nClass constructor()\n\tThis.items:=[]\n\nFunction push($item : Variant)\n\tThis.items.push($item)\n\nFunction pop() : Variant\n\tIf (This.items.length=0)\n\t\treturn Null\n\tEnd if\n\treturn This.items.pop()\n\nFunction get size() : Integer\n\treturn This.items.length"),
("temperature", "class", K("Thermostat") + "The constructor takes $target : Real. Function record($reading : Real) stores a reading; function average() : Real returns the mean of the readings, or 0 without any; function needsHeat() : Boolean is True when the average is below the target.", "c", "Thermostat",
 "var $t : cs.Thermostat:=cs.Thermostat.new(20)\nvar $z : Real:=$t.average()\n$t.record(18)\n$t.record(20)\nreturn [$z; $t.average(); $t.needsHeat()]", [0, 19, True], 0,
 "property target : Real\nproperty readings : Collection\n\nClass constructor($target : Real)\n\tThis.target:=$target\n\tThis.readings:=[]\n\nFunction record($reading : Real)\n\tThis.readings.push($reading)\n\nFunction average() : Real\n\tIf (This.readings.length=0)\n\t\treturn 0\n\tEnd if\n\treturn This.readings.average()\n\nFunction needsHeat() : Boolean\n\treturn This.average()<This.target"),
("basket", "class", K("Basket") + "Function add($name : Text; $price : Real; $quantity : Integer) adds a line and returns the basket itself so that calls can be chained. Function total() : Real returns the sum of price times quantity. Function names() : Collection returns the names in the order added.", "c", "Basket",
 'var $b : cs.Basket:=cs.Basket.new()\n$b.add("tea"; 2; 3).add("jam"; 4; 1)\nreturn [$b.total(); $b.names()]', [10, ["tea", "jam"]], 0,
 "property lines : Collection\n\nClass constructor()\n\tThis.lines:=[]\n\nFunction add($name : Text; $price : Real; $quantity : Integer) : cs.Basket\n\tThis.lines.push({name: $name; price: $price; quantity: $quantity})\n\treturn This\n\nFunction total() : Real\n\tvar $t : Real:=0\n\tvar $l : Object\n\tFor each ($l; This.lines)\n\t\t$t+=($l.price*$l.quantity)\n\tEnd for each\n\treturn $t\n\nFunction names() : Collection\n\treturn This.lines.extract(\"name\")"),
("orda_reports", "orda", M("managersOf") + "It takes $minimum : Integer and returns a Collection with the last names of the employees that manage at least that many other employees (relation directReports, 1->N Employee), using ORDA.", "m", "managersOf",
 "return [managersOf(2); managersOf(3)]", [["Smith"], []], 1,
 '#DECLARE($minimum : Integer) : Collection\nvar $r : Collection:=[]\nvar $e : cs.EmployeeEntity\nFor each ($e; ds.Employee.all())\n\tIf ($e.directReports.length>=$minimum)\n\t\t$r.push($e.lastName)\n\tEnd if\nEnd for each\nreturn $r'),
("orda_close", "orda", M("closeOpen") + "It sets the status to \"closed\" for every employee whose status is \"open\", using ORDA, and returns the Integer number of employees saved successfully.", "m", "closeOpen",
 'var $n : Integer:=closeOpen()\nreturn [$n; ds.Employee.query("status = :1"; "open").length]', [3, 0], 1,
 '#DECLARE() : Integer\nvar $n : Integer:=0\nvar $e : cs.EmployeeEntity\nFor each ($e; ds.Employee.query("status = :1"; "open"))\n\t$e.status:="closed"\n\tIf ($e.save().success)\n\t\t$n+=1\n\tEnd if\nEnd for each\nreturn $n'),
("orda_entity", "orda", K("EmployeeEntity") + "Add a computed attribute fullName (first name, a space, last name) and a function isInCompany($name : Text) : Boolean that is False for an employee without an employer.", "c", "EmployeeEntity",
 'return [ds.Employee.get(1).fullName; ds.Employee.get(1).isInCompany("Acme"); ds.Employee.get(5).isInCompany("Acme")]', ["Anna Smith", True, False], 1,
 'Class extends Entity\n\nFunction get fullName() : Text\n\treturn This.firstName+" "+This.lastName\n\nFunction isInCompany($name : Text) : Boolean\n\tIf (This.employer=Null)\n\t\treturn False\n\tEnd if\n\treturn This.employer.name=$name'),
("orda_dataclass", "orda", K("Employee") + "Add a function earningBetween($low : Real; $high : Real) to the Employee dataclass that returns the entity selection of employees whose salary is within the range, both ends included, highest salary first.", "c", "Employee",
 'return ds.Employee.earningBetween(2000; 4000).extract("salary")', [4000, 3000, 2000], 1,
 'Class extends DataClass\n\nFunction earningBetween($low : Real; $high : Real) : cs.EmployeeSelection\n\treturn This.query("salary >= :1 and salary <= :2 order by salary desc"; $low; $high)'),
]

# Second set, written and frozen after the first run showed what the new card still missed; no card text was tuned on it.
FRESH = [
("count_vowels", "method", M("countVowels") + "It takes $text : Text and returns the Integer number of vowels (a, e, i, o, u), upper or lower case.", "m", "countVowels",
 'return [countVowels("Banana"); countVowels(""); countVowels("EIEIO")]', [3, 0, 5], 0,
 '#DECLARE($text : Text) : Integer\nvar $n; $i : Integer\n$n:=0\nFor ($i; 1; Length($text))\n\tIf (Position(Substring($text; $i; 1); "aeiou")>0)\n\t\t$n+=1\n\tEnd if\nEnd for\nreturn $n'),
("grade_letter", "method", M("gradeLetter") + "It takes $score : Integer and returns \"A\" from 90, \"B\" from 75, \"C\" from 60 and \"F\" below 60.", "m", "gradeLetter",
 "return [gradeLetter(90); gradeLetter(89); gradeLetter(60); gradeLetter(12)]", ["A", "B", "C", "F"], 0,
 '#DECLARE($score : Integer) : Text\nCase of\n\t: ($score>=90)\n\t\treturn "A"\n\t: ($score>=75)\n\t\treturn "B"\n\t: ($score>=60)\n\t\treturn "C"\nEnd case\nreturn "F"'),
("total_by", "method", M("totalByCity") + "It takes $orders : Collection of objects with city (text) and amount (number) and returns an Object with one property per city holding the sum of its amounts.", "m", "totalByCity",
 'var $r : Object:=totalByCity([{city: "Lyon"; amount: 4}; {city: "Kobe"; amount: 1}; {city: "Lyon"; amount: 6}])\nreturn [$r.Lyon; $r.Kobe; OB Keys(totalByCity([])).length]', [10, 1, 0], 0,
 "#DECLARE($orders : Collection) : Object\nvar $r : Object:={}\nvar $o : Object\nFor each ($o; $orders)\n\tIf ($r[$o.city]=Null)\n\t\t$r[$o.city]:=0\n\tEnd if\n\t$r[$o.city]:=$r[$o.city]+$o.amount\nEnd for each\nreturn $r"),
("slug", "method", M("makeSlug") + "It takes $title : Text with words separated by one or more spaces and returns the words in lower case joined with a hyphen, for example \"Hello  Big World\" gives \"hello-big-world\".", "m", "makeSlug",
 'return [makeSlug("Hello  Big World"); makeSlug("one"); makeSlug("")]', ["hello-big-world", "one", ""], 0,
 '#DECLARE($title : Text) : Text\nreturn Lowercase(Split string($title; " "; sk ignore empty strings).join("-"))'),
("address", "method", M("addressLine") + "It takes $a : Object with the properties street and city, each of which may be missing or null, and returns \"street, city\", only the one that exists, or an empty text.", "m", "addressLine",
 'return [addressLine({street: "1 Oak"; city: "Kobe"}); addressLine({city: "Kobe"}); addressLine({street: "1 Oak"; city: Null}); addressLine({})]', ["1 Oak, Kobe", "Kobe", "1 Oak", ""], 0,
 '#DECLARE($a : Object) : Text\nvar $p : Collection:=[]\nIf ($a.street#Null)\n\t$p.push($a.street)\nEnd if\nIf ($a.city#Null)\n\t$p.push($a.city)\nEnd if\nreturn $p.join(", ")'),
("counter", "class", K("TurnCounter") + "The constructor takes $limit : Integer. Function hit() : Boolean counts one hit and returns False, without counting, once the limit is reached. Computed properties count and remaining give the hits so far and the hits left.", "c", "TurnCounter",
 "var $t : cs.TurnCounter:=cs.TurnCounter.new(2)\nvar $a : Boolean:=$t.hit()\nvar $l : Integer:=$t.remaining\n$t.hit()\nreturn [$a; $l; $t.hit(); $t.count]", [True, 1, False, 2], 0,
 "property limit; hits : Integer\n\nClass constructor($limit : Integer)\n\tThis.limit:=$limit\n\tThis.hits:=0\n\nFunction hit() : Boolean\n\tIf (This.hits>=This.limit)\n\t\treturn False\n\tEnd if\n\tThis.hits+=1\n\treturn True\n\nFunction get count() : Integer\n\treturn This.hits\n\nFunction get remaining() : Integer\n\treturn This.limit-This.hits"),
("registry", "class", K("Registry") + "Function set($key : Text; $value : Variant) stores a value; function read($key : Text; $default : Variant) : Variant returns the stored value or $default when the key is unknown; function keys() : Collection returns the known keys.", "c", "Registry",
 'var $r : cs.Registry:=cs.Registry.new()\n$r.set("a"; 1)\n$r.set("a"; 5)\nreturn [$r.read("a"; 0); $r.read("b"; "none"); $r.keys()]', [5, "none", ["a"]], 0,
 "property data : Object\n\nClass constructor()\n\tThis.data:={}\n\nFunction set($key : Text; $value : Variant)\n\tThis.data[$key]:=$value\n\nFunction read($key : Text; $default : Variant) : Variant\n\tIf (This.data[$key]=Null)\n\t\treturn $default\n\tEnd if\n\treturn This.data[$key]\n\nFunction keys() : Collection\n\treturn OB Keys(This.data)"),
("orda_raise", "orda", M("raiseLow") + "Using ORDA, it adds $amount : Real to the salary of every employee earning less than $below : Real, saves each one, and returns the Integer number saved successfully. Parameters in this order: $below, $amount.", "m", "raiseLow",
 'var $n : Integer:=raiseLow(2500; 100)\nreturn [$n; ds.Employee.query("salary = :1"; 2100).length]', [2, 1], 1,
 '#DECLARE($below : Real; $amount : Real) : Integer\nvar $n : Integer:=0\nvar $e : cs.EmployeeEntity\nFor each ($e; ds.Employee.query("salary < :1"; $below))\n\t$e.salary:=$e.salary+$amount\n\tIf ($e.save().success)\n\t\t$n+=1\n\tEnd if\nEnd for each\nreturn $n'),
("orda_company", "orda", K("CompanyEntity") + "Add a computed attribute staffCount giving the number of employees of the company (relation employees, 1->N Employee) and a function hasStaff() : Boolean.", "c", "CompanyEntity",
 'var $c : cs.CompanyEntity:=ds.Company.query("name = :1"; "Acme").first()\nreturn [$c.staffCount=ds.Employee.query("employer.name = :1"; "Acme").length; $c.staffCount>0; $c.hasStaff()]', [True, True, True], 1,
 "Class extends Entity\n\nFunction get staffCount() : Integer\n\treturn This.employees.length\n\nFunction hasStaff() : Boolean\n\treturn This.employees.length>0"),
("orda_names", "orda", M("namesEarning") + "Using ORDA, it takes $minimum : Real and returns the last names of the employees earning at least that much as one Text, in alphabetical order, separated by \", \"; an empty text when there are none.", "m", "namesEarning",
 'return [namesEarning(4000); namesEarning(9999)]', ["Jones, Smythe, Stone", ""], 1,
 '#DECLARE($minimum : Real) : Text\nreturn ds.Employee.query("salary >= :1 order by lastName"; $minimum).extract("lastName").join(", ")'),
]


def grade(task, answer, build="21R5"):
    blocks = re.findall(r"```[\w.-]*[ \t]*\n(.*?)```", answer, re.S)
    if not blocks:
        return False, "no code block"
    code = max(blocks, key=len)
    kw = {"classes": {task[4]: code}} if task[3] == "c" else {"methods": {task[4]: code}}
    for _ in range(3):  # tool4d sometimes exits at startup without output
        r = lab.run(build, [("r", task[5])], timeout=20, **kw)[0]
        if "unparsable" in r:  # the answer returned something that is not data: wrong, not a harness error
            return False, r["unparsable"][:300]
        if "r" in r:
            return r["r"] == task[6], json.dumps(r["r"], ensure_ascii=False)[:300]
    return False, "no output"


if __name__ == "__main__":  # every task must be solvable
    for t in TASKS + FRESH:
        print(t[0], *grade(t, "```4d\n" + t[8] + "\n```"))
