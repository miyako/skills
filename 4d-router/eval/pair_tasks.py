"""Test sets for pairing the 4dlang card with other skills. Both were frozen before the rule was written.

ROUTES: (prompt, files, topic skill, does the answer need 4D code?)
TASKS: coding tasks whose topic skill is not 4dlang, graded by execution; fields as in syntax_tasks.py.
"""
import re
import syntax_tasks as S

# No ".4dm" in the wording: a named source file already selects 4dlang, so pairing would change nothing.
M = lambda n: f"Write the 4D project method {n}. "
K = lambda n: f"Write the 4D class {n}. "
ROUTES = [
("Give me the ten best-paid employees as an entity selection.", [], "4dorda", 1),
("Rewrite this loop with ORDA: ALL RECORDS([Invoice]) then NEXT RECORD until End selection.", ["Project/Sources/Methods/invoiceLoop.4dm"], "4dorda", 1),
("在庫が10未満の製品をORDAで検索する処理を書いてください。", [], "4dorda", 1),
("Ajoute un attribut calculé âge à la classe d'entité Personne.", ["Project/Sources/Classes/PersonneEntity.4dm"], "4dorda", 1),
("Get rid of the C_REAL and C_DATE lines in this old routine.", ["Project/Sources/Methods/oldCalc.4dm"], "4dmodernise", 1),
("Replace the deprecated _o_ commands in this file.", ["Project/Sources/Methods/legacyPrint.4dm"], "4dmodernise", 1),
("Open the preferences dialog in its own window without blocking the caller.", [], "4dstartup", 1),
("Ask a vision model what is in the picture field and store the answer.", [], "4daikit", 1),
("Compute an embedding for each article and find the nearest ones to a question.", [], "4dembeddings", 1),
("The compiler says 'The variable $total has not been explicitly declared'. Repair it.", ["Project/Sources/Methods/sum.4dm"], "4dcompile-errors", 1),
("Write the form method that fills the list box when the form loads.", ["Project/Sources/Forms/Orders/method.4dm"], "4dform", 1),
("When the user double-clicks a row, my object method should open the detail record.", ["Project/Sources/Forms/Orders/form.4DForm"], "4dform", 1),
("Add a form class with a function that saves the edited customer.", ["Project/Sources/Forms/Customer/form.4DForm"], "4dform", 1),
("Write a method that reads customers.dbf and creates a record per row.", ["import/customers.dbf"], "4ddbf", 1),
("Write a method that switches the interface language at run time.", [], "4dlocalise", 1),
("Move the OK button to the bottom right and align it with Cancel.", ["Project/Sources/Forms/Orders/form.4DForm"], "4dform", 0),
("Make the window resizable and let the list box grow with it.", ["Project/Sources/Forms/Orders/form.4DForm"], "4dform", 0),
("Give all headings the title class in the style sheet.", ["Project/Sources/styleSheets.css"], "4dcss", 0),
("Turn on the web server at startup.", ["Project/Sources/settings.4DSettings"], "4dsettings", 0),
("Rename the field qty to quantity in the structure.", ["Project/Sources/catalog.4DCatalog"], "4dcatalog", 0),
("Add the German translations to the XLIFF file.", ["Resources/de.lproj/app.xlf"], "4dlocalise", 0),
("Hide this method from the Run Method dialog.", ["Project/Sources/Methods/helper.4dm"], "4dmethods", 0),
("Convert this binary database to a project.", ["Old/Shop.4DB"], "4dconversion", 0),
("Take a screenshot of the Orders form from the command line.", [], "4dcli", 0),
("Write a bug report for 4D about this crash.", [], "4dbugreport", 0),
("What is a good name for a cat?", [], None, 0),
("fix this", [], None, 0),
]
TASKS = [
("p_total", "orda", M("payrollOf") + "It takes $company : Text and returns the Real total of the salaries of the employees whose employer has that name, using ORDA; 0 when there are none.", "m", "payrollOf",
 'return [payrollOf("Acme"); payrollOf("Globex"); payrollOf("Nobody")]', [10000, 6000, 0], 1,
 '#DECLARE($company : Text) : Real\nvar $s : cs.EmployeeSelection:=ds.Employee.query("employer.name = :1"; $company)\nIf ($s.length=0)\n\treturn 0\nEnd if\nreturn $s.sum("salary")'),
("p_band", "orda", M("salaryBands") + "Using ORDA, it returns an Object with the properties low, middle and high holding how many employees earn below 2500, from 2500 up to but not including 5000, and 5000 or more.", "m", "salaryBands",
 "var $r : Object:=salaryBands()\nreturn [$r.low; $r.middle; $r.high]", [2, 2, 2], 1,
 '#DECLARE() : Object\nreturn {low: ds.Employee.query("salary < 2500").length; middle: ds.Employee.query("salary >= 2500 and salary < 5000").length; high: ds.Employee.query("salary >= 5000").length}'),
("p_find", "orda", M("firstNameOf") + "Using ORDA, it takes $id : Integer and returns the first name of the employee with that ID, or \"nobody\" when there is no such employee.", "m", "firstNameOf",
 "return [firstNameOf(4); firstNameOf(99)]", ["Dan", "nobody"], 1,
 '#DECLARE($id : Integer) : Text\nvar $e : cs.EmployeeEntity:=ds.Employee.get($id)\nIf ($e=Null)\n\treturn "nobody"\nEnd if\nreturn $e.firstName'),
("p_create", "orda", M("addProjects") + "Using ORDA, it takes $titles : Collection of texts, creates one Project entity per title, skipping titles that already exist, and returns the Integer number created.", "m", "addProjects",
 'var $n : Integer:=addProjects(["Alpha"; "Gamma"; "Delta"])\nreturn [$n; ds.Project.query("title = :1"; "Gamma").length; ds.Project.all().length]', [2, 1, 4], 1,
 '#DECLARE($titles : Collection) : Integer\nvar $n : Integer:=0\nvar $t : Text\nvar $p : cs.ProjectEntity\nFor each ($t; $titles)\n\tIf (ds.Project.query("title = :1"; $t).length=0)\n\t\t$p:=ds.Project.new()\n\t\t$p.title:=$t\n\t\tIf ($p.save().success)\n\t\t\t$n+=1\n\t\tEnd if\n\tEnd if\nEnd for each\nreturn $n'),
("p_entity", "orda", K("EmployeeEntity") + "Add to the Employee entity a function describe() : Text that returns the first name, then \" at \" and the employer's name when there is an employer, for example \"Anna at Acme\" or just \"Eve\".", "c", "EmployeeEntity",
 "return [ds.Employee.get(1).describe(); ds.Employee.get(5).describe()]", ["Anna at Acme", "Eve"], 1,
 'Class extends Entity\n\nFunction describe() : Text\n\tIf (This.employer=Null)\n\t\treturn This.firstName\n\tEnd if\n\treturn This.firstName+" at "+This.employer.name'),
("p_classic", "orda", "Rewrite this classic 4D code with ORDA as the 4D project method openTotal, returning the Real result:\nQUERY([Employee]; [Employee]status=\"open\")\n$total:=0\nWhile (Not(End selection([Employee])))\n  $total:=$total+[Employee]salary\n  NEXT RECORD([Employee])\nEnd while\n", "m", "openTotal",
 "return openTotal()", 11000, 1,
 '#DECLARE() : Real\nreturn ds.Employee.query("status = :1"; "open").sum("salary")'),
("p_modern1", "modernise", "Modernise this old 4D project method taxed: no C_ declarations, no $0, $1 or $2.\nC_REAL($0;$1)\nC_LONGINT($2)\n$0:=Round($1*(1+($2/100));2)\n", "m", "taxed",
 "return [taxed(10; 20); taxed(3.333; 0)]", [12, 3.33], 0,
 "#DECLARE($amount : Real; $percent : Integer) : Real\nreturn Round($amount*(1+($percent/100)); 2)"),
("p_modern2", "modernise", "Modernise this old 4D project method padLeft: no C_ declarations, no $0, $1 or $2, keep the behaviour.\nC_TEXT($0;$1;$t)\nC_LONGINT($2)\n$t:=$1\nWhile (Length($t)<$2)\n  $t:=\"0\"+$t\nEnd while\n$0:=$t\n", "m", "padLeft",
 'return [padLeft("7"; 3); padLeft("1234"; 2)]', ["007", "1234"], 0,
 '#DECLARE($text : Text; $size : Integer) : Text\nvar $t : Text:=$text\nWhile (Length($t)<$size)\n\t$t:="0"+$t\nEnd while\nreturn $t'),
]


def grade(task, answer, build="21R5"):
    ok, detail = S.grade(task, answer, build)
    if ok and task[1] == "modernise":
        code = max(re.findall(r"```[\w.-]*[ \t]*\n(.*?)```", answer, re.S), key=len)
        if re.search(r"(?m)^\s*C_[A-Z]+|\$\d", code):
            return False, "works, but still has C_ declarations or numbered parameters"
    return ok, detail


if __name__ == "__main__":  # every task must be solvable
    for t in TASKS:
        print(t[0], *grade(t, "```4d\n" + t[8] + "\n```", "21R4"))
