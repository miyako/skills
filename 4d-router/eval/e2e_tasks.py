"""End-to-end tasks: the model writes 4D code, tool4d compiles and runs it against assertions.

Each check is (4D expression that must be True, label). 'dev' tasks may inform card tuning;
'holdout' tasks were frozen with them, before any model output was inspected.
"""


def t(i, split, name, prompt, checks, kind="method"):
    return {"id": i, "split": split, "name": name, "kind": kind, "prompt": prompt, "checks": checks,
            "files": [f"Project/Sources/{'Classes' if kind == 'class' else 'Methods'}/{name}.4dm"]}


TASKS = [
    t("e01", "dev", "netPrice",
      "Write the project method netPrice($price : Real; $rate : Real; $tax : Real) : Real returning the price, minus $rate percent of the price, plus $tax.",
      [("netPrice(1000; 10; 80)=980", "discount then tax"), ("netPrice(200; 50; 5)=105", "half price")]),
    t("e02", "dev", "splitTags",
      "Write the project method splitTags($s : Text) : Collection that splits a comma separated string, trims spaces around each tag and drops empty tags.",
      [('splitTags(" a, b ,,c ").join("|")="a|b|c"', "trim and drop"), ('splitTags("").length=0', "empty")]),
    t("e03", "dev", "maxOf",
      "Write the project method maxOf($values : Collection) : Variant returning the largest number in the collection, or Null when the collection is empty.",
      [("maxOf([3; 9; 2])=9", "max"), ("maxOf([-5; -2])=-2", "negatives"), ("maxOf([])=Null", "empty is null")]),
    t("e04", "dev", "Person",
      "Write the class Person with a constructor($first : Text; $last : Text) and a computed property fullName returning first and last name separated by one space.",
      [('cs.Person.new("Ada"; "Lovelace").fullName="Ada Lovelace"', "fullName")], "class"),
    t("e05", "holdout", "invoiceTotal",
      "Write the project method invoiceTotal($lines : Collection) : Real. Each element has qty and price. Return the sum of qty times price; if that sum is below 5000, add a shipping fee of 500.",
      [("invoiceTotal([{qty: 2; price: 1000}; {qty: 1; price: 500}])=3000", "with fee"),
       ("invoiceTotal([{qty: 10; price: 1000}])=10000", "no fee"), ("invoiceTotal([])=500", "empty")]),
    t("e06", "holdout", "fullName",
      "Write the project method fullName($person : Object) : Text joining first, middle and last with single spaces. middle may be missing, Null or an empty string.",
      [('fullName({first: "A"; middle: "B"; last: "C"})="A B C"', "all"), ('fullName({first: "A"; last: "C"})="A C"', "missing"),
       ('fullName({first: "A"; middle: Null; last: "C"})="A C"', "null"), ('fullName({first: "A"; middle: ""; last: "C"})="A C"', "empty")]),
    t("e07", "holdout", "countByStatus",
      "Write the project method countByStatus($items : Collection) : Object that returns, for each distinct value of the status property, how many items have it.",
      [('countByStatus([{status: "open"}; {status: "done"}; {status: "open"}]).open=2', "open"),
       ('countByStatus([{status: "open"}; {status: "done"}; {status: "open"}]).done=1', "done")]),
    t("e08", "holdout", "isValidPort",
      "Write the project method isValidPort($text : Text) : Boolean that is True only if the text is a whole number from 1 to 65535 with nothing else in it.",
      [('isValidPort("8443")', "ok"), ('Not(isValidPort("0"))', "zero"), ('Not(isValidPort("65536"))', "too big"),
       ('Not(isValidPort("80a"))', "letters"), ('Not(isValidPort(""))', "empty"), ('Not(isValidPort("8.5"))', "decimal")]),
    t("e09", "holdout", "sumEvenSquares",
      "Write the project method sumEvenSquares($n : Integer) : Integer returning the sum of the squares of the even numbers from 1 to $n.",
      [("sumEvenSquares(6)=56", "6"), ("sumEvenSquares(1)=0", "1")]),
    t("e10", "holdout", "midpoint",
      "Write the project method midpoint($left : Real; $right : Real; $width : Real) : Real returning the left coordinate that centres an object of the given width between $left and $right.",
      [("midpoint(100; 300; 50)=175", "centre"), ("midpoint(0; 10; 4)=3", "small")]),
    t("e11", "holdout", "Basket",
      "Write the class Basket with a constructor that starts with an empty items collection, a function add($price : Real) that appends the price, and a computed property total returning the sum of the items.",
      [("cs.Basket.new().total=0", "empty"), ("_basket().total=30", "add")], "class"),
    t("e12", "holdout", "nonEmptyLines",
      "Write the project method nonEmptyLines($file : 4D.File) : Collection returning the lines of the text file that are not empty.",
      [("nonEmptyLines(_sample()).length=2", "two lines")]),
]
HELPERS = {
    "_basket": "#DECLARE() : cs.Basket\nvar $b : cs.Basket:=cs.Basket.new()\n$b.add(10)\n$b.add(20)\nreturn $b\n",
    "_sample": '#DECLARE() : 4D.File\nvar $f : 4D.File:=File("/PACKAGE/sample.txt")\n$f.setText("one\\n\\ntwo\\n")\nreturn $f\n',
}

# for compile_tasks.json: a filled playlist, since a check is a single expression
HELPERS["playlistDemo"] = ('#DECLARE() : cs.Playlist\nvar $p : cs.Playlist:=cs.Playlist.new()\n$p.add("a"; 100)\n$p.add("b"; 145)\nreturn $p\n')
HELPERS["tallyDemo"] = ('#DECLARE() : cs.Tally\nvar $t : cs.Tally:=cs.Tally.new()\n$t.vote("al")\n$t.vote("bo")\n$t.vote("bo")\nreturn $t\n')
